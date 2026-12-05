---
id: BUG-0070
artifact: bug
status: done
pr: 186
severity: critical
violates: REQ-3103
enters: implement
found: 2026-12-05
revised: 2026-12-05
---

# `meowctl remove` of one tool runs the uninstall hook of its package manager

Removing one component also runs the uninstall hooks of the components it was
reached through, so `meowctl remove` of a Homebrew tool uninstalls Homebrew.

## Reproduction

meowctl 0.2.0 at commit `1948a4e`, built by meowctl-stdlib's CI and run by
`scripts/pm-smoke-test.sh` on `macos-latest` (CI run 47572064949, third
attempt). `local.star` declares only `test-brew` and the other `test-*`
components; `@stdlib//components/brew` is reached through `test-brew`'s
`after` list. The script runs:

```bash
meowctl --config "$CONFIG_DIR" remove --verbose test-brew
```

## What the system does

The plan runs `uninstall` for both `test-brew` and `@stdlib//components/brew`,
and the brew component's hook downloads and runs Homebrew's `uninstall.sh
--force`. Every later step then fails with `brew is not on PATH`. Arch fails
the same way after `remove test-mise` uninstalls `mise`. `Plan::compute` in
`crates/meowctl-engine/src/plan.rs` scopes a filter to the named components and
everything they depend on, and never reads `Component::declared`.

## What it should do, and why

[REQ-3103] marks a component reached through transitive expansion "because a
`meowctl remove` of one tool must not run the uninstall hook of the package
manager it was reached through". `v0.1.0`'s `runLifecyclePhaseSet` gives
uninstall only the components the configuration declares, and keeps the rest
for ordering ("otherwise uninstalling a single tool would tear down the whole
PM").

## Triage

An approved requirement covers it, so it enters at implement. It is critical
because it uninstalls a package manager and everything that manager installed,
which a rollback can't restore.

## Closed by

`removing_a_tool_leaves_its_package_manager_alone` in
`crates/meowctl-engine/tests/plan.rs` plans `remove` of a tool reached through
a package manager, and fails if the manager's uninstall hook would run.

## Plan

1. In `crates/meowctl-engine/src/plan.rs`, an uninstall-family phase
   (`uninstall_check`, `uninstall`, `uninstall_cleanup`) skips a component the
   configuration didn't declare, with the reason `FilteredOut`, one of the
   three [REQ-3052] allows: like `v0.1.0`, it stays in the graph for ordering
   and runs no hook. Install, update and upgrade phases are unchanged. A test
   in `crates/meowctl-engine/tests/plan.rs` plans `remove` of a tool reached
   through a package manager.

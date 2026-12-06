---
id: BUG-0090
artifact: bug
status: done
pr: 188
severity: minor
violates: REQ-2710
enters: requirements
found: 2026-12-05
revised: 2026-12-05
---

# A `pkg()` is dispatched in `install_configure` as well as in `install`

`meowctl apply` installs every package a file declares at its top level twice,
once in `install` and again in `install_configure`, where `v0.1.0` installs it
once.

## Reproduction

meowctl 0.2.0 at commit `ae15f13`, macOS. A component declares a package at the
top level of its file and has an `install` hook, and an install phase set runs
over it, as `crates/meowctl-engine/tests/running.rs` does with a scripted
executor:

```python
component("tools")
pkg("brew", "top")
def install(ctx):
    pass
```

## What the system does

The handler's `install_pkg` runs in `install` and again in
`install_configure`, so `brew install top` runs twice, and a scripted executor
with one result for it fails the second time. `wanted` in
`crates/meowctl-engine/src/runner.rs` accepts an install declaration in
`Install`, `InstallConfigure` and `Upgrade`, and a `pkg()` called inside an
`install_configure` hook installs too.

## What it should do, and why

`v0.1.0`'s `PMRegistry.Dispatch` in `internal/pkg/registry.go` calls
`install_pkg` only for the `install` phase and does nothing for
`install_configure` ("Phases like verify, update do not trigger pkg
dispatch"), whether the declaration came from the top level or from a hook. No
requirement states the phases, so REQ-2710 states this one.

## Triage

No requirement covers it, so this enters at requirements. It is minor: the
second install is usually a no-op, but it doubles the time an apply spends in
package managers, and a handler that isn't idempotent fails.

## Closed by

`a_top_level_package_installs_once` in `crates/meowctl-engine/tests/running.rs`
runs an install phase set over a top-level `pkg()`, and fails if its handler
runs more than once.

## Plan

1. `wanted` in `crates/meowctl-engine/src/runner.rs` no longer accepts an
   install declaration in `InstallConfigure`, which serves the top-level loop
   in `run_component` and the hook-level `Interrogator::dispatch` alike. A test
   in `crates/meowctl-engine/tests/running.rs` runs an install phase set over a
   top-level `pkg()` and checks that it installs once.

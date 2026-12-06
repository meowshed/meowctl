---
id: BUG-0080
artifact: bug
status: done
pr: 187
severity: major
violates: REQ-2708
enters: requirements
found: 2026-12-05
revised: 2026-12-05
---

# A `repo()` inside a hook adds the repository only after the hook returns

A hook that adds a repository with `repo()` and then installs a package from it
fails, because meowctl adds the repository only once the whole hook has
returned, where `v0.1.0` adds it before `repo()` returns.

## Reproduction

meowctl 0.2.0 at commit `abea156`, built by meowctl-stdlib's CI and run by
`scripts/pm-smoke-test.sh` in the `fedora:latest` container (CI run
47572064949, fourth attempt). The standard library's `mise` component runs in
its `install` hook:

```python
repo(manager = "dnf", copr = "jdxcode/mise")
pkg(manager = "dnf", name = "mise")
```

## What the system does

`sudo dnf install -y mise` runs first and exits 1, then the copr repository is
enabled, and the next component fails with `mise is not on PATH`. Since
BUG-0050 a hook's `pkg()` dispatches at once, while `repo()` still goes to the
accumulator and `run_component` in `crates/meowctl-engine/src/runner.rs`
dispatches it after the hook.

## What it should do, and why

`v0.1.0`'s `builtinRepo` in `internal/starlark/builtins.go` accumulates a
module-level `repo()` and dispatches a hook-level one immediately, as
`builtinPkg` does. REQ-2706 states this for `pkg()`, `unpkg()` and `uppkg()`
and not for `repo()`, so the record lacks a requirement: REQ-2708 states it.

## Triage

No requirement covers `repo()`, so this enters at requirements, where REQ-2708
is written. The fix restores `v0.1.0`'s behaviour, so it needs no decision of
its own (I14). It is major because every component that adds a repository and
installs from it in one hook fails; the failed run rolls back.

## Closed by

`a_hook_can_install_from_a_repository_it_just_added` in
`crates/meowctl-engine/tests/running.rs` runs a hook that adds a repository and
installs from it, and fails if `add_repo` runs after the install.

## Plan

1. `repo()` called while a hook runs dispatches at once, through a
   `dispatch_repo` method on `PackageManagers` beside `dispatch`, whose default
   dispatches nothing, and which the engine's `Interrogator` implements with the
   same handler call and failure message as `run_component`'s repository loop.
   A `repo()` at the top level of a file is still collected. A test in
   `crates/meowctl-engine/tests/running.rs` runs a hook that adds a repository
   and then installs from it.

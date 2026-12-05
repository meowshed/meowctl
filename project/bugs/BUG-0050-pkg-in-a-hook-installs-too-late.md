---
id: BUG-0050
artifact: bug
status: done
pr: 183
severity: major
violates: REQ-2706
enters: requirements
found: 2026-12-05
revised: 2026-12-05
---

# A `pkg()` inside a hook installs the package only after the hook returns

A hook that declares a package with `pkg()` and then runs that package's
program fails, because meowctl installs the package only once the whole hook
has returned, where `v0.1.0` installs it before `pkg()` returns.

## Reproduction

meowctl 0.2.0 at commit `2d463b4`, built by meowctl-stdlib's CI on
`ubuntu-latest` and `macos-latest`, run by `scripts/pm-smoke-test.sh` in
meowctl-stdlib pull request 23. The standard library's `flatpak` component runs
in its `install` hook:

```python
pkg(manager = "apt", name = "flatpak")
ctx.run("flatpak", ["remote-add", "--if-not-exists", "flathub", ...])
```

## What the system does

The run fails with `ctx.run: flatpak is not on PATH` at
`@stdlib//components/flatpak:25`, and flatpak is installed only afterwards,
when the engine dispatches the hook's collected declarations
(`crates/meowctl-engine/src/runner.rs`, the loop over
`evaluated.declarations.packages` in `run_component`). The same order fails
`luarocks`, whose `mise where lua` runs before `lua` is installed, and
Alpine's `python`, whose `pip3` runs before `py3-pip` is installed. Every
integration job of meowctl-stdlib has failed since its CI moved to the Rust
meowctl on 2026-09-19.

## What it should do, and why

`v0.1.0`'s `builtinPkg` in `internal/starlark/builtins.go` accumulates a
module-level `pkg()` for deferred dispatch, and dispatches a hook-level one
immediately through the `ctx`'s package-manager registry ("Hook-level call:
dispatch immediately via ctx's PMRegistry"). The standard library is written
against that, and ADR-0002 makes `v0.1.0`'s behaviour the contract. No
requirement states when a hook's declaration is dispatched, so the record lacks
one: REQ-2706 states it.

## Triage

No requirement covers the behaviour, so this enters at requirements, where
REQ-2706 is written. The fix restores `v0.1.0`'s behaviour, so it needs no
decision of its own (I14), and the plan below carries it. It is major because
every component that installs a tool and then configures it in one hook fails,
and the standard library has several; no data is lost, because the failed run
rolls back.

## Closed by

`a_hook_can_use_a_package_it_just_declared` and
`a_hook_declaration_runs_where_the_hook_makes_it` in
`crates/meowctl-engine/tests/running.rs` run a hook that uses a package on the
line after declaring it, and fail if the handler runs after the hook.

## Plan

1. `pkg()`, `unpkg()` and `uppkg()` called while a hook runs dispatch at once.
   `crates/meowctl-starlark` marks its evaluation context while a hook runs,
   and gives the `PackageManagers` trait a `dispatch` method whose default
   dispatches nothing, so a builtin keeps collecting where no engine answers.
   `crates/meowctl-engine/src/runner.rs` implements `dispatch` on
   `Interrogator`, which already reaches handlers for `query_pm`, with the
   same phase filter, handler call and failure message as `Runner::dispatch`.
   A declaration at the top level of a file is still collected and dispatched
   after the hook, as `v0.1.0` does. Tests in
   `crates/meowctl-engine/tests/running.rs` run a hook that declares a package
   and then reads what the handler wrote.

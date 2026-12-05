---
id: BUG-0060
artifact: bug
status: done
pr: 185
severity: major
violates: REQ-2825
enters: implement
found: 2026-12-05
revised: 2026-12-05
---

# `ctx.add_path` never reaches the `PATH` a later `ctx.run` searches

`ctx.add_path(dir)` only emits a `PathPrepended` event, so a later `ctx.run`
still can't find a program in that directory, and a component that installs a
tool and then runs it fails with "not on PATH".

## Reproduction

meowctl 0.2.0 at commit `689057a`, built by meowctl-stdlib's CI and run by
`scripts/pm-smoke-test.sh` on `macos-latest` (CI run 47572064949, second
attempt). The standard library's `luarocks` handler runs:

```python
lua_dir = ctx.run("mise", ["where", "lua"]).stdout.strip()
ctx.add_path(lua_dir + "/luarocks/bin")
ctx.run("luarocks", ["install", name])
```

## What the system does

The log shows `PATH += /Users/runner/.local/share/mise/installs/lua/5.4.9/luarocks/bin`,
then `ctx.run: luarocks is not on PATH`. `add_path` in
`crates/meowctl-ctx/src/value.rs` emits the event and changes nothing else, and
`find_on_path` in `crates/meowctl-exec/src/lib.rs` reads only the process's
`PATH`. The same gap fails `mise` on Fedora, which the `mise` component installs
into `~/.local/bin`, and `direnv` on Alpine.

## What it should do, and why

[REQ-2825] says `add_path(dir)` prepends the directory to the `PATH` every later
`run` in this process sees, which is what `v0.1.0`'s `starAddPath` does with
`os.Setenv`, and [REQ-2906] says it does nothing when the directory is already
first.

## Triage

An approved requirement covers it, so it enters at implement. It is major
because every component that installs a tool outside the `PATH` meowctl
started with and then runs it fails; the failed run rolls back, so nothing is
lost.

## Closed by

`a_run_finds_a_program_in_a_prepended_directory` and
`prepending_the_first_directory_again_changes_nothing` in
`crates/meowctl-exec/tests/execution.rs` run a script that only a prepended
directory holds, and fail if a run can't find it.

## Plan

1. `crates/meowctl-exec` keeps the directories `add_path` prepended for the
   life of the process, in front of the process's `PATH`. `find_on_path`
   searches them first, and `RealExecutor` passes the combined `PATH` to the
   child unless the command sets `PATH` itself. A directory already first is
   not added again [REQ-2906]. `ctx.add_path` in `crates/meowctl-ctx` adds to
   it, except in a dry run, where `v0.1.0` changes nothing either, and still
   emits `PathPrepended` [REQ-1044]. A test in
   `crates/meowctl-exec/tests/execution.rs` runs a script that only an added
   directory holds.

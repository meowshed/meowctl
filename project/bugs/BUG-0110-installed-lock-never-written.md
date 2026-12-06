---
id: BUG-0110
artifact: bug
status: done
pr: 194
severity: major
violates: REQ-1230
enters: implement
found: 2026-12-05
revised: 2026-12-05
---

# `installed.lock` is never written, so every apply runs every module component again

meowctl reads `installed.lock` to tell which modules changed, but never writes
it, so the fingerprints in it stay at whatever `v0.1.0` last wrote, and every
apply treats every module as changed.

## Reproduction

meowctl 0.2.3 at commit `327aa27`, macOS. A configuration last applied with
`v0.1.0` on 2026-09-28 pins dotmeow 0.3.44 and stdlib 0.2.24 in `deps.lock`.
Run `meowctl apply` twice in a row.

## What the system does

Both runs execute `install` for all 142 module components and report only the
four local ones as already done. `installed.lock` still carries its
2026-09-28 modification time and records dotmeow 0.3.32 and stdlib 0.2.17.
`apply` in `crates/meowctl-cli/src/run/commands.rs` reads the file and passes
its fingerprints to `stale_components`, which finds both modules changed and
clears every component's completion records; nothing writes the file
afterwards.

## What it should do, and why

[REQ-1230] says `installed.lock` records each installed component with the
fingerprint of the module it was installed from. `v0.1.0`'s `runApply` writes
it after a successful apply through `computeNewInstalled`: every declared
component with its current fingerprint, or, for an apply scoped to some
components, the earlier records with those components updated.

## Triage

An approved requirement covers it, so it enters at implement. It is major
because every apply repeats all the work of a first install, which takes a
minute where it should take seconds, reinstalls casks that track `latest`, and
asks again any question a component doesn't remember.

## Closed by

`a_whole_apply_records_every_declared_component` and
`a_scoped_apply_keeps_the_other_records` in
`crates/meowctl-cli/src/run/commands.rs` check what `apply` records, and fail
if a declared component is missing or a scoped run drops an earlier record.

## Plan

1. After a successful run of the install phase set, `apply` writes
   `installed.lock` with every declared component and its current module
   fingerprint, merged over the earlier records when the run was scoped to
   some components, as `computeNewInstalled` does. A dry run, a failed run and
   an interrupted one write nothing. Unit tests in
   `crates/meowctl-cli/src/run/commands.rs` cover the unscoped and the scoped
   result.

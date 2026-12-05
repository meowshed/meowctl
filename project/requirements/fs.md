---
artifact: requirements
topic: fs
revised: 2026-12-05
---

# Fs

## REQ-1401

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`FileSystem` MUST cover exactly the operations the rest of the workspace needs:
reading a file, writing a file, appending to a file, removing a file, copying a
file, creating and removing a symlink, reading a symlink's target, creating a
directory, listing a directory, renaming, and querying metadata including
whether a path exists and whether it is a symlink.

The alternative was a broader trait covering everything `std::fs` offers, which
lost because each method needs three implementations and an inverse story, so
unused breadth is cost with no user; revisit it if a component needs an
operation the set omits (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-001` in `docs/spec/fs.md`.

## REQ-1402

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every `FileSystem` method MUST take an already-resolved absolute path.

A dry-run implementation that resolved paths differently from the real one would
report a plan that doesn't match what runs (from docs/spec/fs.md, high). The
alternative was resolving paths inside the trait, which lost because a dry run
that resolved differently from the real run would plan against different files;
revisit it if path resolution becomes uniform enough to sink into the trait
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-002` in `docs/spec/fs.md`, its first obligation.

## REQ-1403

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A write MUST be atomic: the implementation writes a temporary file in the
destination's directory and renames it into place, so a reader never observes a
partial file and a crash mid-write leaves the prior content.

`internal/lock/write.go` and `internal/state/state.go` both do this, and the
lock files depend on it (from docs/spec/fs.md, high). The alternative was
writing in place, which lost because a reader sees a partial lock file and a
crash loses the previous one, and the record says it never reverses, because the
lock files depend on it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-003` in `docs/spec/fs.md`.

## REQ-1404

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A created file MUST have mode `0o600` and a created directory `0o700`, matching
`v0.1.0`, except where a caller passes an explicit mode.

Configuration holds secrets often enough that the default has to be the narrow
one (from docs/spec/fs.md, high). `v0.1.0` creates a lock file's parent
directory with mode `0o755` in `internal/lock/write.go` and the sentinel's with
`0o700` in `internal/state/state.go`, for the same directory, and `0o700` is the
value here because the config directory holds whatever a user's components put
in it (from docs/spec/fs.md, high). The alternative was reproducing `v0.1.0`'s
mixed `0755` and `0700`, which lost because reproducing an inconsistency is
transcribing a bug; revisit it if someone needs the config directory
group-readable (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-004` in `docs/spec/fs.md`.

## REQ-1405

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The trait MUST expose setting a file's executable bit, and reporting it.

This is the one exception [REQ-1404] allows, and it exists because a module
tarball ships scripts meowctl later executes; see [REQ-2432] (from
docs/spec/fs.md, high). It is the executable bit rather than a mode because that
is the whole of what the caller decides, since `v0.1.0` normalises every
extracted file to `0o644` or `0o755` and nothing asks for a third value (from
docs/spec/fs.md, high). The alternative was letting the module extractor `chmod`
directly, which lost because a path around the trait is a path a dry run can't
intercept, and the executable bit is the one mode a caller decides; revisit it
if modules stop shipping executables (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-005` in `docs/spec/fs.md`, its first obligation.

## REQ-1406

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`remove` MUST remove a file, a symlink, or an empty directory.

The recursive method exists for the module cache, which replaces a module's
directory when it no longer matches what was recorded; see [REQ-2442] (from
docs/spec/fs.md, high). `v0.1.0` has no equivalent, because nothing there
removes a cache entry, and a module whose files changed under it is evaluated as
it stands (from docs/spec/fs.md, high). The alternative was one `remove` that
takes a directory too, or recursion at the call site, which lost because an undo
removing one empty directory and a cache discarding a subtree are different
decisions, and a single method makes the dangerous one the default; revisit it
if nothing needs to discard a subtree (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-006` in `docs/spec/fs.md`, its first obligation.

## REQ-1410

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`RealFs` MUST perform the effect against the real filesystem.

`RealFs` is the implementation the binary constructs for every run that isn't a
dry run, so a real filesystem effect happens there or nowhere, and `DryRunFs`
and `MemFs` stand in for it only in a dry run and in tests (from
https://github.com/meowshed/meowctl/pull/57, high). No alternative was
considered, because it is the baseline (from
docs/design/0.2.0-requirement-tradeoffs.md:66, high).

Migrated from `R-FS-010` in `docs/spec/fs.md`.

## REQ-1411

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DryRunFs` MUST perform no mutation.

A hook that reads a file it just wrote in a dry run has to see plausible content
(from docs/spec/fs.md, high). In `v0.1.0` a dry run is `if c.caps.DryRun`
repeated through every effectful method, so the guarantee that a dry run writes
nothing holds only as long as nobody forgets a branch, and somebody did (from
docs/spec/fs.md, high). The alternative was skipping effectful calls at the call
site, which lost because that is `v0.1.0`, and the branch was forgotten once
already, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-011` in `docs/spec/fs.md`, its first obligation.

## REQ-1412

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DryRunFs` MUST answer a read of a path it recorded a write for with the content
of that write, not with what is on disk.

Without this a hook that writes a file and then reads it back takes a different
branch under `--dry-run` than it will under a real run, and the plan stops
predicting the run (from docs/spec/fs.md, high). `v0.1.0`'s dry run is a set of
early returns and remembers nothing it pretended to write, and this requirement
exists because `--dry-run` is specified here as a prediction of the run (from
docs/spec/fs.md, high). The alternative was passing every read to disk, which
lost because a hook that writes then reads takes a different branch under
`--dry-run`; revisit it if the recorded writes get large enough to matter (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-012` in `docs/spec/fs.md`.

## REQ-1413

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`MemFs` MUST hold the whole tree in memory and touch no disk.

It exists for tests, and it is what makes the engine testable without a
temporary directory (from docs/spec/fs.md, high). The alternative was using a
temporary directory in tests, which lost because every engine test then needs a
filesystem and cleanup, and none can run in parallel safely, and the record
expects nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-FS-013` in `docs/spec/fs.md`.

## REQ-1414

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The three implementations MUST be interchangeable behind a trait object.
`meowctl-cli` constructs one from the flags and passes it down; no other crate
chooses.

The alternative was generics in place of a trait object, which lost because that
monomorphises the engine over three filesystems for no measured gain; revisit it
if a measurement shows the virtual call costs something (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-014` in `docs/spec/fs.md`.

## REQ-1420

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Creating a symlink over an existing symlink MUST replace it.

`internal/ctx/methods.go` reads the prior target before replacing, and
[REQ-2014] depends on getting it (from docs/spec/fs.md, high). The alternative
was failing on an existing symlink, which lost because re-running `apply` is the
normal case and would fail every time, and the record expects nothing to reverse
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-020` in `docs/spec/fs.md`, its first obligation.

## REQ-1421

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Creating a symlink over an existing regular file MUST fail unless the caller
asked for a backup.

The alternative was silently overwriting a regular file, which lost because a
user loses a file they wrote by hand, with no record, and the record expects
nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-021` in `docs/spec/fs.md`, its first obligation.

## REQ-1422

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Removing a symlink MUST fail when the path is not a symlink, so that a mistaken
`remove_symlink` on a real file cannot delete it.

A mistaken `remove_symlink` on a real file can't delete it (from
docs/spec/fs.md, high). The alternative was removing whatever is at the path,
which lost because `remove_symlink` on a mistyped path would delete a real file,
and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-022` in `docs/spec/fs.md`.

## REQ-1430

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every method MUST return a typed error carrying the path and the operation.

A caller that surfaces "permission denied" without saying which file sends the
user to read a hook's source to find out (from docs/spec/fs.md, high). The
alternative was propagating the OS error, which lost because "permission denied"
with no path sends the user reading hook sources, and the record expects nothing
to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-030` in `docs/spec/fs.md`.

## REQ-1431

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failed atomic write MUST remove its temporary file.

`v0.1.0` does this on every error branch in `internal/lock/write.go`, and
leaving `.meowctl-lock-*.tmp` files behind in the config directory is the
failure to avoid (from docs/spec/fs.md, high). The alternative was leaving the
temporary file, which lost because `.meowctl-lock-*.tmp` files accumulate in the
config directory, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-031` in `docs/spec/fs.md`.

## REQ-1432

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A read of a file that does not exist MUST be distinguishable from a read that
failed for another reason.

Callers treat a missing lock file as a clean slate and a missing config file as
an error (from docs/spec/fs.md, high). The alternative was one error kind for
every read failure, which lost because callers treat a missing lock as a clean
slate and a missing config as fatal, and the record expects nothing to reverse
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-032` in `docs/spec/fs.md`.

## REQ-1433

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DryRunFs` MUST fail where `RealFs` would fail for a reason it can see: a write
into a directory that does not exist and was not recorded as created, a symlink
over a regular file with no backup requested.

A dry run that succeeds where the real run will fail is worse than no dry run
(from docs/spec/fs.md, high). `v0.1.0`'s dry run is a set of early returns and
predicts no failure, and this requirement exists because `--dry-run` is
specified here as a prediction of the run (from docs/spec/fs.md, high). The
alternative was letting a dry run succeed at everything, which lost because a
dry run that succeeds where the real run fails is worse than none; revisit it if
false negatives become the common complaint (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-033` in `docs/spec/fs.md`.

## REQ-1500

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `FileSystem` trait MUST NOT expand `~`, join a relative path against a
working directory, or consult the environment.

A dry-run implementation that resolved paths differently from the real one would
report a plan that doesn't match what runs (from docs/spec/fs.md, high). The
alternative was resolving paths inside the trait, which lost because a dry run
that resolved differently from the real run would plan against different files;
revisit it if path resolution becomes uniform enough to sink into the trait
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-002` in `docs/spec/fs.md`, its second obligation.

## REQ-1501

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Setting and reporting a file's executable bit MUST be a no-op on a platform
without mode bits.

This is the one exception [REQ-1404] allows, and it exists because a module
tarball ships scripts meowctl later executes; see [REQ-2432] (from
docs/spec/fs.md, high). It is the executable bit rather than a mode because that
is the whole of what the caller decides, since `v0.1.0` normalises every
extracted file to `0o644` or `0o755` and nothing asks for a third value (from
docs/spec/fs.md, high). The alternative was letting the module extractor `chmod`
directly, which lost because a path around the trait is a path a dry run can't
intercept, and the executable bit is the one mode a caller decides; revisit it
if modules stop shipping executables (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Its tests run only on a platform without mode bits, which means Windows: CI runs
on Linux only and `mise run check-windows` only compiles, so the evidence still
missing is a Windows CI job (from CLAUDE.md, high).

Migrated from `R-FS-005` in `docs/spec/fs.md`, its second obligation.

## REQ-1502

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`remove` MUST refuse a directory that is not empty.

The recursive method exists for the module cache, which replaces a module's
directory when it no longer matches what was recorded; see [REQ-2442] (from
docs/spec/fs.md, high). `v0.1.0` has no equivalent, because nothing there
removes a cache entry, and a module whose files changed under it is evaluated as
it stands (from docs/spec/fs.md, high). The alternative was one `remove` that
takes a directory too, or recursion at the call site, which lost because an undo
removing one empty directory and a cache discarding a subtree are different
decisions, and a single method makes the dangerous one the default; revisit it
if nothing needs to discard a subtree (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-006` in `docs/spec/fs.md`, its second obligation.

## REQ-1503

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The trait MUST also expose removing a directory and everything in it, which is a
separate method because the two are different decisions: one is an undo, the
other discards a subtree.

The recursive method exists for the module cache, which replaces a module's
directory when it no longer matches what was recorded; see [REQ-2442] (from
docs/spec/fs.md, high). `v0.1.0` has no equivalent, because nothing there
removes a cache entry, and a module whose files changed under it is evaluated as
it stands (from docs/spec/fs.md, high). The alternative was one `remove` that
takes a directory too, or recursion at the call site, which lost because an undo
removing one empty directory and a cache discarding a subtree are different
decisions, and a single method makes the dangerous one the default; revisit it
if nothing needs to discard a subtree (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-006` in `docs/spec/fs.md`, its third obligation.

## REQ-1504

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every mutating method of `DryRunFs` MUST succeed, record the intent, and return
what the caller would have seen.

A hook that reads a file it just wrote in a dry run has to see plausible content
(from docs/spec/fs.md, high). In `v0.1.0` a dry run is `if c.caps.DryRun`
repeated through every effectful method, so the guarantee that a dry run writes
nothing holds only as long as nobody forgets a branch, and somebody did (from
docs/spec/fs.md, high). The alternative was skipping effectful calls at the call
site, which lost because that is `v0.1.0`, and the branch was forgotten once
already, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-011` in `docs/spec/fs.md`, its second obligation.

## REQ-1505

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Reads on `DryRunFs` MUST pass through to the real filesystem, because a hook
that reads a file it just wrote in a dry run has to see plausible content.

A hook that reads a file it just wrote in a dry run has to see plausible content
(from docs/spec/fs.md, high). In `v0.1.0` a dry run is `if c.caps.DryRun`
repeated through every effectful method, so the guarantee that a dry run writes
nothing holds only as long as nobody forgets a branch, and somebody did (from
docs/spec/fs.md, high). The alternative was skipping effectful calls at the call
site, which lost because that is `v0.1.0`, and the branch was forgotten once
already, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-011` in `docs/spec/fs.md`, its third obligation.

## REQ-1506

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When creating a symlink replaces an existing symlink, the implementation MUST
report the prior target so the caller can journal an inverse.

`internal/ctx/methods.go` reads the prior target before replacing, and
[REQ-2014] depends on getting it (from docs/spec/fs.md, high). The alternative
was failing on an existing symlink, which lost because re-running `apply` is the
normal case and would fail every time, and the record expects nothing to reverse
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-020` in `docs/spec/fs.md`, its second obligation.

## REQ-1507

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When a backup is requested, the file MUST be renamed to a sibling path before
the symlink is created.

The alternative was silently overwriting a regular file, which lost because a
user loses a file they wrote by hand, with no record, and the record expects
nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-021` in `docs/spec/fs.md`, its second obligation.

## REQ-1508

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When a backup is requested, the sibling path the file was renamed to MUST be
reported to the caller.

The alternative was silently overwriting a regular file, which lost because a
user loses a file they wrote by hand, with no record, and the record expects
nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-FS-021` in `docs/spec/fs.md`, its third obligation.

## REQ-1570

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Creating a symlink on Windows MUST fail with an unsupported-operation error
naming the link path.

Windows distinguishes a file link from a directory link and needs a privilege
for either, so refusing is better than creating the wrong kind of link (from
https://github.com/meowshed/meowctl/pull/57 and
crates/meowctl-fs/src/real.rs:294-308, high). It is the sibling of REQ-1501,
which makes the executable bit a no-op on a platform without mode bits.

Added during onboarding from the research on decision 6; the shipped `RealFs`
returns `ErrorKind::Unsupported` inside an error that names the link path (from
crates/meowctl-fs/src/real.rs:294-308, high).

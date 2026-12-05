---
artifact: requirements
topic: ops
revised: 2026-12-05
---

# Ops

## REQ-2001

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Op` MUST have exactly these nine journalled variants: `WriteFile`,
`AppendFile`, `CopyFile`, `Symlink`, `LinkFile`, `Mkdir`, `Download`,
`DefaultsWrite`, and `PlistSet`.

The other four, `Remove`, `RemoveDir`, `RestoreBackup` and `Nothing`, are what
an inverse is: undoing a `Symlink` that created a link is removing it, and
undoing a `Mkdir` of a directory that already existed is doing nothing (from
docs/spec/ops.md, high). Without them `inverse()` could not return an `Op` (from
docs/spec/ops.md, high). `is_journaled` is the line between the two groups, and
REQ-2020 is what makes it matter: a journal written by one binary has to replay
under the other, and `v0.1.0` knows only the nine (from docs/spec/ops.md, high).
The alternatives were an open trait any crate can implement, or exactly nine
variants with no inverse-only ones (from
docs/design/0.2.0-requirement-tradeoffs.md, high). An open set cannot be
replayed by a binary that does not know the variant, and exactly nine leaves
`inverse()` nothing to return, which is the whole of operations being data (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if an effect must
be added by a plugin (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-001` in `docs/spec/ops.md`, its first obligation.

## REQ-2002

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Op::apply` MUST perform the effect through a `FileSystem`.

This is what makes a dry run and an in-memory test possible (from
docs/spec/ops.md, high). The alternative was to let an `Op` use `std::fs`, which
lost because dry run and `MemFs` would both stop working (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-002` in `docs/spec/ops.md`, its first obligation.

## REQ-2003

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Op::inverse` MUST be computed before the effect is applied, because it depends
on the state the effect is about to destroy: the prior content of a file, the
prior target of a symlink, whether a directory already existed.

The alternative was to compute the inverse after applying, which lost because
the state it needs has been destroyed by then (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-003` in `docs/spec/ops.md`.

## REQ-2004

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Applying an `Op` and then applying its inverse MUST restore the filesystem to
the state it had before.

`v0.1.0` fails this in three places, all found by writing that test: undoing a
`link_file` leaves the backup behind, undoing an `append_file` that created its
file leaves a zero-byte file, and undoing a `mkdir` removes one directory where
`mkdir -p` created a chain (from docs/spec/ops.md, high). Each is repaired here,
and each needed a field in the journal payload that `v0.1.0` ignores (from
docs/spec/ops.md, high). The alternative was to test only the risky inverses,
which lost because the failure is a variant added later whose inverse is subtly
wrong (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if the
property test proves too slow to run per commit (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-004` in `docs/spec/ops.md`, its first obligation.

## REQ-2005

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `Op` that finds the system already in its target state MUST still produce a
correct inverse.

Re-linking an already-correct symlink must not journal a removal that would
delete the user's working configuration (from docs/spec/ops.md, high). The
alternative was to skip journaling a no-op, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-005` in `docs/spec/ops.md`.

## REQ-2010

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`WriteFile`'s inverse MUST restore the prior content when the file existed.

`inverseWriteFile` carries exactly this distinction, and the `had_prior` flag is
what separates them (from docs/spec/ops.md, high). The alternative was to always
delete on undo, which lost because undoing a write to a file that existed would
destroy the user's original (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-010` in `docs/spec/ops.md`, its first obligation.

## REQ-2011

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`AppendFile` MUST wrap what it appends in begin and end markers carrying an
identifier.

`inverseAppendFile` stores the marker; `removeMarkedBlock` is the removal (from
docs/spec/ops.md, high). The alternatives were to truncate what was appended, or
to always generate the marker (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Truncating loses an edit made between apply and undo, and always
generating one means a component re-running appends a second block in place of
replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if markers prove unreliable in a format that cannot carry comments
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-011` in `docs/spec/ops.md`, its first obligation.

## REQ-2012

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`CopyFile`'s inverse MUST delete the destination.

The alternative was to restore prior content at the destination, which lost
because `copy_file` in `v0.1.0` journals a delete, and matching it keeps
journals interoperable (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if parity with `v0.1.0` is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-012` in `docs/spec/ops.md`.

## REQ-2013

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Mkdir`'s inverse MUST remove the directory only when meowctl created it.

`inverseMkdir.created_by_meowctl` is the flag (from docs/spec/ops.md, high). The
alternative was to always remove the directory, which lost because it would
remove `~/.config` because a component created a file in it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-013` in `docs/spec/ops.md`, its first obligation.

## REQ-2014

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Symlink`'s inverse MUST re-create the prior symlink when one existed.

The alternative was to always remove the link, which lost because a component
that re-points an existing symlink would leave nothing behind (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-014` in `docs/spec/ops.md`, its first obligation.

## REQ-2015

- class: functional
- status: superseded
- revised: 2026-10-31
- elaborates:
- verification: behavioural

`LinkFile`'s inverse MUST remove the symlink.

A backup that is not restored is how a user loses a file they had before meowctl
ran (from docs/spec/ops.md, high). The alternative was to remove the link and
stop, which lost because the backup is the user's original file, and not
restoring it is data loss (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-015` in `docs/spec/ops.md`, its first obligation.

## REQ-2016

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Download`'s inverse MUST restore prior content when the destination existed.

The alternative was to always delete the download, which lost for the reason
REQ-2010 gives: undoing a write to a file that existed would destroy the user's
original (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-016` in `docs/spec/ops.md`, its first obligation.

## REQ-2017

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DefaultsWrite` and `PlistSet` MUST record the prior value.

This is new behaviour: in `v0.1.0` both operations apply with no journal entry
at all, so a failed run leaves the user's system preferences changed with no
record of what they were (from docs/spec/ops.md, high). The alternative was to
leave them unjournaled, as `v0.1.0` does, which lost because these are the two
operations a user notices most (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a prior value proves unreadable for some key, which would
make the inverse a lie (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-017` in `docs/spec/ops.md`, its first obligation.

## REQ-2020

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The journal MUST be a file of newline-delimited JSON records, one per operation,
in the format `internal/rollback/rollback.go` writes: a sequence number, the
phase, the component, the kind, and the inverse payload.

The field names are reproduced exactly, so a journal left by one binary is
readable by the other (from docs/spec/ops.md, high). The alternative was a new,
tidier format, which lost because two binaries share a config directory during
the rewrite, and a journal written by one must replay under the other (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it once the Go tree
is deleted, a condition the cutover has met without reversing the requirement
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-020` in `docs/spec/ops.md`, its first obligation.

## REQ-2021

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A record MUST be appended and flushed to disk before its operation is applied.

A crash between the append and the effect leaves a journal that replays a no-op,
which is safe; the reverse order leaves an effect with no undo, which is not
(from docs/spec/ops.md, high). The alternative was to apply and then journal,
which lost for that reason (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-021` in `docs/spec/ops.md`.

## REQ-2022

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replay MUST apply inverses in reverse sequence order.

The alternative was forward order, which lost because it undoes a `mkdir` before
the writes inside it (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-022` in `docs/spec/ops.md`.

## REQ-2023

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replay MUST continue after an individual inverse fails.

Stopping at the first failure leaves the rest of the run un-undone, which is
worse than a partial restore (from docs/spec/ops.md, high). The alternative was
to stop at the first failure, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-023` in `docs/spec/ops.md`, its first obligation.

## REQ-2024

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replay MUST report one of three outcomes: every inverse applied, some applied,
or none.

These map to the `ok`, `partial`, and `failed` values `state.toml` records; see
REQ-1244 (from docs/spec/ops.md, high). The alternative was a boolean, which
lost because `partial` is the outcome a user most needs to see, and `state.toml`
already has three values (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if parity with `v0.1.0` is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-024` in `docs/spec/ops.md`.

## REQ-2025

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The journal MUST be truncated after a successful run.

The alternative was to leave the journal, which lost because every run would
replay the last one's operations (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-025` in `docs/spec/ops.md`, its first obligation.

## REQ-2026

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `Op` MUST NOT be journaled during a dry run.

The `DryRunFs` makes the effects no-ops, and a journal of things that did not
happen would replay into damage (from docs/spec/ops.md, high). The alternative
was to journal the dry run, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-026` in `docs/spec/ops.md`, its first obligation.

## REQ-2030

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A journal record that cannot be parsed MUST NOT abort the replay of the records
around it.

The alternative was to abort on a bad record, which lost because one corrupt
line strands every earlier operation (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-030` in `docs/spec/ops.md`, its first obligation.

## REQ-2031

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An inverse whose target no longer exists MUST succeed rather than fail.

A user who deleted the file meowctl created has already achieved what the
inverse wanted (from docs/spec/ops.md, high). The alternative was to fail when
the target is gone, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-031` in `docs/spec/ops.md`.

## REQ-2032

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When the journal append fails, the operation MUST NOT be applied.

An effect applied with no record of how to undo it is the state this component
exists to prevent (from docs/spec/ops.md, high). The alternative was to apply
anyway and warn, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-032` in `docs/spec/ops.md`.

Reworded during onboarding from the failure-path research to state the effect,
not the error; the shipped `Core::apply` appends the inverse and returns on any
error before `op.apply`, and a test checks it (from
crates/meowctl-ctx/src/state.rs:142-164 and
crates/meowctl-ctx/tests/surface.rs:694, high).

## REQ-2033

- class: functional
- status: approved
- revised: 2026-10-31
- elaborates:
- verification: behavioural
- supersedes: [REQ-2015]

`LinkFile`'s inverse MUST re-create the prior symlink when the link replaced
one, and remove the symlink otherwise.

A symlink a config file sits behind is the user's working setup, and removing
it on undo leaves the file gone: a failed apply on 2026-10-31 deleted 24 such
links, among them `~/.ssh/config` and every file under `~/.config/fish`
(BUG-0045). REQ-2015 removed the link in every case, which `Symlink`'s
inverse doesn't do (REQ-2014), and ADR-0052 records the break from `v0.1.0`.

## REQ-2100

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Op` MAY carry further variants that express an inverse.

The other four, `Remove`, `RemoveDir`, `RestoreBackup` and `Nothing`, are what
an inverse is: undoing a `Symlink` that created a link is removing it, and
undoing a `Mkdir` of a directory that already existed is doing nothing (from
docs/spec/ops.md, high). Without them `inverse()` could not return an `Op` (from
docs/spec/ops.md, high). `is_journaled` is the line between the two groups, and
REQ-2020 is what makes it matter: a journal written by one binary has to replay
under the other, and `v0.1.0` knows only the nine (from docs/spec/ops.md, high).
The alternatives were an open trait any crate can implement, or exactly nine
variants with no inverse-only ones (from
docs/design/0.2.0-requirement-tradeoffs.md, high). An open set cannot be
replayed by a binary that does not know the variant, and exactly nine leaves
`inverse()` nothing to return, which is the whole of operations being data (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if an effect must
be added by a plugin (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-001` in `docs/spec/ops.md`, its second obligation.

## REQ-2101

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The further variants that express an inverse MUST NOT be written to a journal.

The other four, `Remove`, `RemoveDir`, `RestoreBackup` and `Nothing`, are what
an inverse is: undoing a `Symlink` that created a link is removing it, and
undoing a `Mkdir` of a directory that already existed is doing nothing (from
docs/spec/ops.md, high). Without them `inverse()` could not return an `Op` (from
docs/spec/ops.md, high). `is_journaled` is the line between the two groups, and
REQ-2020 is what makes it matter: a journal written by one binary has to replay
under the other, and `v0.1.0` knows only the nine (from docs/spec/ops.md, high).
The alternatives were an open trait any crate can implement, or exactly nine
variants with no inverse-only ones (from
docs/design/0.2.0-requirement-tradeoffs.md, high). An open set cannot be
replayed by a binary that does not know the variant, and exactly nine leaves
`inverse()` nothing to return, which is the whole of operations being data (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if an effect must
be added by a plugin (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-001` in `docs/spec/ops.md`, its third obligation.

## REQ-2102

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Op::apply` MUST NOT touch the filesystem by any other route.

This is what makes a dry run and an in-memory test possible (from
docs/spec/ops.md, high). The alternative was to let an `Op` use `std::fs`, which
lost because dry run and `MemFs` would both stop working (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-002` in `docs/spec/ops.md`, its second obligation.

## REQ-2103

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Restoring the prior state by applying an `Op` and then its inverse MUST hold for
every variant.

`v0.1.0` fails this in three places, all found by writing that test: undoing a
`link_file` leaves the backup behind, undoing an `append_file` that created its
file leaves a zero-byte file, and undoing a `mkdir` removes one directory where
`mkdir -p` created a chain (from docs/spec/ops.md, high). Each is repaired here,
and each needed a field in the journal payload that `v0.1.0` ignores (from
docs/spec/ops.md, high). The alternative was to test only the risky inverses,
which lost because the failure is a variant added later whose inverse is subtly
wrong (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if the
property test proves too slow to run per commit (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-004` in `docs/spec/ops.md`, its second obligation.

## REQ-2104

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A property test over `MemFs` MUST check that applying an `Op` and then its
inverse restores the prior state.

`v0.1.0` fails this in three places, all found by writing that test: undoing a
`link_file` leaves the backup behind, undoing an `append_file` that created its
file leaves a zero-byte file, and undoing a `mkdir` removes one directory where
`mkdir -p` created a chain (from docs/spec/ops.md, high). Each is repaired here,
and each needed a field in the journal payload that `v0.1.0` ignores (from
docs/spec/ops.md, high). The alternative was to test only the risky inverses,
which lost because the failure is a variant added later whose inverse is subtly
wrong (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if the
property test proves too slow to run per commit (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-004` in `docs/spec/ops.md`, its third obligation.

## REQ-2105

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`WriteFile`'s inverse MUST delete the file when it did not exist.

`inverseWriteFile` carries exactly this distinction, and the `had_prior` flag is
what separates them (from docs/spec/ops.md, high). The alternative was to always
delete on undo, which lost because undoing a write to a file that existed would
destroy the user's original (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-010` in `docs/spec/ops.md`, its second obligation.

## REQ-2106

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`AppendFile`'s inverse MUST remove the block those markers delimit rather than
truncating the file.

`inverseAppendFile` stores the marker; `removeMarkedBlock` is the removal (from
docs/spec/ops.md, high). The alternatives were to truncate what was appended, or
to always generate the marker (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Truncating loses an edit made between apply and undo, and always
generating one means a component re-running appends a second block in place of
replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if markers prove unreliable in a format that cannot carry comments
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-011` in `docs/spec/ops.md`, its second obligation.

## REQ-2107

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `AppendFile` marker identifier MUST default to a generated one.

`inverseAppendFile` stores the marker; `removeMarkedBlock` is the removal (from
docs/spec/ops.md, high). The alternatives were to truncate what was appended, or
to always generate the marker (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Truncating loses an edit made between apply and undo, and always
generating one means a component re-running appends a second block in place of
replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if markers prove unreliable in a format that cannot carry comments
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-011` in `docs/spec/ops.md`, its third obligation.

## REQ-2108

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `AppendFile` marker identifier MUST be overridable by the caller, because
`ctx.append_file` takes a `marker` argument; see REQ-2828.

`inverseAppendFile` stores the marker; `removeMarkedBlock` is the removal (from
docs/spec/ops.md, high). The alternatives were to truncate what was appended, or
to always generate the marker (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Truncating loses an edit made between apply and undo, and always
generating one means a component re-running appends a second block in place of
replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if markers prove unreliable in a format that cannot carry comments
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-011` in `docs/spec/ops.md`, its fourth obligation.

## REQ-2109

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Mkdir`'s inverse MUST do nothing when the directory already existed.

`inverseMkdir.created_by_meowctl` is the flag (from docs/spec/ops.md, high). The
alternative was to always remove the directory, which lost because it would
remove `~/.config` because a component created a file in it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-013` in `docs/spec/ops.md`, its second obligation.

## REQ-2110

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Symlink`'s inverse MUST remove the link when no prior symlink existed.

The alternative was to always remove the link, which lost because a component
that re-points an existing symlink would leave nothing behind (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-014` in `docs/spec/ops.md`, its second obligation.

## REQ-2111

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`LinkFile`'s inverse MUST restore the backed-up original when a backup was
taken.

A backup that is not restored is how a user loses a file they had before meowctl
ran (from docs/spec/ops.md, high). The alternative was to remove the link and
stop, which lost because the backup is the user's original file, and not
restoring it is data loss (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-015` in `docs/spec/ops.md`, its second obligation.

## REQ-2112

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Download`'s inverse MUST delete the file when the destination did not exist.

The alternative was to always delete the download, which lost for the reason
REQ-2010 gives: undoing a write to a file that existed would destroy the user's
original (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-016` in `docs/spec/ops.md`, its second obligation.

## REQ-2113

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The inverses of `DefaultsWrite` and `PlistSet` MUST restore the recorded prior
value.

This is new behaviour: in `v0.1.0` both operations apply with no journal entry
at all, so a failed run leaves the user's system preferences changed with no
record of what they were (from docs/spec/ops.md, high). The alternative was to
leave them unjournaled, as `v0.1.0` does, which lost because these are the two
operations a user notices most (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a prior value proves unreadable for some key, which would
make the inverse a lie (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-017` in `docs/spec/ops.md`, its second obligation.

## REQ-2114

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Where no prior value existed, the inverse MUST delete the key rather than write
an empty one.

This is new behaviour: in `v0.1.0` both operations apply with no journal entry
at all, so a failed run leaves the user's system preferences changed with no
record of what they were (from docs/spec/ops.md, high). The alternative was to
leave them unjournaled, as `v0.1.0` does, which lost because these are the two
operations a user notices most (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a prior value proves unreadable for some key, which would
make the inverse a lie (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-017` in `docs/spec/ops.md`, its third obligation.

## REQ-2115

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Reading the prior value MUST be part of computing the inverse, per REQ-2003,
because `defaults read` after the write returns the new value.

This is new behaviour: in `v0.1.0` both operations apply with no journal entry
at all, so a failed run leaves the user's system preferences changed with no
record of what they were (from docs/spec/ops.md, high). The alternative was to
leave them unjournaled, as `v0.1.0` does, which lost because these are the two
operations a user notices most (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a prior value proves unreadable for some key, which would
make the inverse a lie (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-017` in `docs/spec/ops.md`, its fourth obligation.

## REQ-2116

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A journal written by `v0.1.0` MUST replay under `v0.2.0`.

The field names are reproduced exactly, so a journal left by one binary is
readable by the other (from docs/spec/ops.md, high). The alternative was a new,
tidier format, which lost because two binaries share a config directory during
the rewrite, and a journal written by one must replay under the other (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it once the Go tree
is deleted, a condition the cutover has met without reversing the requirement
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

The source also required the reverse, which [REQ-2190] now carries apart,
because nothing can run `v0.1.0` since the Go tree and the compatibility corpus
were deleted; this half is held by fixtures in the `v0.1.0` format (from
CLAUDE.md parity_is_the_contract, high).

Migrated from `R-OPS-020` in `docs/spec/ops.md`, its second obligation.

## REQ-2117

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replay MUST report which inverses failed.

Stopping at the first failure leaves the rest of the run un-undone, which is
worse than a partial restore (from docs/spec/ops.md, high). The alternative was
to stop at the first failure, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-023` in `docs/spec/ops.md`, its second obligation.

## REQ-2118

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A non-empty journal at startup MUST be reported as an interrupted previous run;
see REQ-3042.

The alternative was to leave the journal, which lost because every run would
replay the last one's operations (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-025` in `docs/spec/ops.md`, its second obligation.

## REQ-2119

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A journal file MUST NOT be created during a dry run.

The `DryRunFs` makes the effects no-ops, and a journal of things that did not
happen would replay into damage (from docs/spec/ops.md, high). The alternative
was to journal the dry run, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-OPS-026` in `docs/spec/ops.md`, its second obligation.

## REQ-2120

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A journal record that cannot be parsed MUST be reported and skipped, because the
alternative is a corrupt line stranding every earlier operation.

The alternative was to abort on a bad record, which lost because one corrupt
line strands every earlier operation (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-OPS-030` in `docs/spec/ops.md`, its second obligation.

## REQ-2140

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run that journals MUST NOT start its first phase unless its journal file can
be written.

A failure found at the first reversible effect comes after every earlier
non-reversible step, such as `ctx.run` or a package install, has already run
with nothing to undo it.

Added during onboarding from the failure-path research; the shipped
`Journal::open` only reads, and the first `append` creates the file, so an
unwritable configuration directory is found at the first reversible effect (from
crates/meowctl-ops/src/journal.rs:87-100 and journal.rs:155-162, high).

## REQ-2141

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A journal record MUST stay readable on its own when the record before it was
torn.

Replay skips a line it can't parse [REQ-2030], so a record joined onto a torn
one loses its inverse along with the torn record.

Added during onboarding from the failure-path research; the shipped `append`
writes after whatever the file ends with, so a partial `writeln` leaves a line
with no newline and the next record joins it (from
crates/meowctl-ops/src/journal.rs:155-162, medium: inferred from the code, not
probed).

## REQ-2190

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: judgement
- verifier: person

A journal written by `v0.2.0` MUST replay under `v0.1.0`.

Two binaries share a config directory during the rewrite, so a journal written
by one must replay under the other (from
docs/design/0.2.0-requirement-tradeoffs.md, high). A reviewer holds this by
comparing the journal `v0.2.0` writes against the format
`internal/rollback/rollback.go` recorded, because nothing can run `v0.1.0` since
the Go tree and the compatibility corpus were deleted (from CLAUDE.md
parity_is_the_contract, high).

Added during onboarding from the research on thin requirements, as the reverse
half of [REQ-2116]; the shipped journal reproduces the `v0.1.0` field names.

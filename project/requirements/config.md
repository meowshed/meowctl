---
artifact: requirements
topic: config
revised: 2026-12-05
---

# Config

## REQ-1201

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The component MUST own exactly these names, as `internal/cli/config.go` declares
them: `init.star`, `local.star`, `deps.mod`, `deps.lock`, `deps.local.mod`,
`deps.local.lock`, `state.toml`, `installed.lock`, `pkgs.lock`,
`pkgs.local.lock`, and `.hook-error`.

`.hook-error` was missing from an earlier draft of this list, which named the
files a run reads and writes and overlooked the one a shell spawn writes (from
docs/spec/config.md, high). The alternative was letting each crate name the file
it reads, which lost because `v0.1.0` does for `installed.lock` and `pkgs.lock`,
and both ended up defined inside `apply.go`, and the record expects nothing to
reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-001` in `docs/spec/config.md`.

## REQ-1202

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every write MUST be atomic through `FileSystem`; see [REQ-1403].

These files are read by the next run and by a second binary, and a partial one
is indistinguishable from a valid one that lost data (from docs/spec/config.md,
high). `v0.1.0` is atomic for `deps.lock` and `state.toml` and isn't for
`deps.mod`, which `internal/modfile/modfile.go` writes with a plain
`os.WriteFile` (from docs/spec/config.md, high). Making all of them atomic is a
deliberate change, because a `deps.mod` truncated by a crash during
`meowctl dep add` leaves a configuration that doesn't parse (from
docs/spec/config.md, high). The alternative was writing `deps.mod` with a plain
write, as `modfile.Write` does, which lost because a crash during
`meowctl dep add` leaves a `deps.mod` that doesn't parse, and the record expects
nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-002` in `docs/spec/config.md`.

## REQ-1203

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A file that does not exist MUST parse as its empty value where `v0.1.0` treats
it that way: an absent lock file is a clean slate, an absent `state.toml` is a
first run, an absent `local.star` is no local components.

The alternative was treating every absent file as an error, which lost because a
first run has no lock and no state, and erroring makes `init` the only working
command, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-003` in `docs/spec/config.md`, its first obligation.

## REQ-1204

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A configuration directory holding `meowctl.star` but no `init.star` MUST be
reported as the pre-rename layout, with the three `mv` commands that migrate it.
`reportLegacyConfig` in `internal/cli/commands.go` is the message.

The alternative was reading `meowctl.star` as a fallback, which lost because
that is a compatibility shim for a rename, carried forever; revisit it if the
rename is old enough that nobody has the old layout (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-004` in `docs/spec/config.md`, its first obligation.

## REQ-1210

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`init.star`, `local.star` and `deps.mod` MUST be evaluated by
`meowctl-starlark`. This component never evaluates one.

A second implementation of the language is a second set of semantics, and the
two drift (from docs/spec/config.md, high). This component parses the files only
for [REQ-1250] and [REQ-1251], which change one declaration without disturbing
the rest of the file, and parsing to locate a statement isn't evaluating it
(from docs/spec/config.md, high). A file one accepts and the other rejects would
mean `meowctl add` succeeding on a configuration that then fails to apply, so
the dialect is named in both crates and a test runs one file through both (from
docs/spec/config.md, high). The alternative was parsing `init.star` with a small
parser, which lost because that makes two grammars for one language, and the
second is always slightly wrong, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-010` in `docs/spec/config.md`, its first obligation.

## REQ-1211

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`deps.mod` MUST support the statements `internal/modfile/modfile.go` documents:
`module(name, version)`, `dep(name, version)` for a registry dependency,
`dep(name, source)` for a GitHub dependency, and `replace(name, path)` or
`replace(name, source)`.

A module's own `MODULE.meow` uses the same statements plus `compat` on
`module()`; see [REQ-2206] (from docs/spec/config.md, high). Meowctl writes
`deps.mod` and never writes a `MODULE.meow`, so this component's writer emits no
`compat` (from docs/spec/config.md, high). The alternative was a TOML manifest,
which lost because `deps.mod` is Starlark today and users edit it; revisit it if
parity is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-011` in `docs/spec/config.md`.

## REQ-1212

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `dep()` MUST carry a version or a source, never both and never neither, and a
`replace()` a path or a source on the same terms.

`internal/modfile/modfile.go` refuses both at parse time, with "version and
source are mutually exclusive", "exactly one of version or source is required",
and the same pair for `replace` (from docs/spec/config.md, high). An earlier
draft enforced the rule only in `meowctl dep add`, so a hand-written `deps.mod`
carrying both parsed, and the module then resolved from whichever field the
resolver reached for first (from docs/spec/config.md, high). [REQ-1210] merged
the separate `dep()` grammars of `deps.mod` and `init.star`, and the validation
had to move with the merge rather than be dropped in it (from
docs/spec/config.md, high). The alternative was allowing both and preferring
one, which lost because a `dep()` with both is ambiguous about where it came
from and the lock can't say, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-012` in `docs/spec/config.md`, its first obligation.

## REQ-1213

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Writing `deps.mod` MUST emit keyword arguments in the order `name`, then
`version` or `source`.

`v0.1.0` requires this order for its regular-expression rewriter, and here it is
required so the two binaries produce identical files (from docs/spec/config.md,
high). The alternative was writing whatever order is convenient, which lost
because two binaries writing the same file have to produce the same bytes;
revisit it if the Go tree is deleted (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-013` in `docs/spec/config.md`.

## REQ-1214

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A written `deps.mod` MUST reproduce `modfile.Write` byte for byte: the header
comment, `module()` across four lines with indented keyword arguments, each
`dep()` on one line, a blank line after the dependency block, and each
`replace()` on one line.

The header `v0.1.0` writes names the file `meowctl.mod`, which the rename to
`deps.mod` left behind (from docs/spec/config.md, high). The file is compared
byte for byte, and correcting the header is a `0.3.0` change that costs a corpus
rebaseline and buys a comment nobody reads (from docs/spec/config.md, high). The
alternative was correcting the header, which names the pre-rename `meowctl.mod`,
which lost because the file is compared byte for byte, and fixing a stale
comment costs a corpus rebaseline and buys nothing a user reads; revisit it if
the Go tree is deleted (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-014` in `docs/spec/config.md`, its first obligation.

## REQ-1220

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`deps.lock` MUST be TOML with the four tables `internal/lock/lock.go` defines:
`meta`, `modules`, `github-modules`, and `packages`.

The alternative was a cleaner schema, which lost because the schema is shared
with `v0.1.0`, and a key rename is a broken lock for anyone with both binaries;
revisit it if the Go tree is deleted and a migration ships (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-020` in `docs/spec/config.md`, its first obligation.

## REQ-1221

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`files`, when present, MUST map each extracted path, relative to the module
root, to its own integrity hash.

Nothing writes it, because `v0.1.0` declares the table and never fills it, and
`v0.2.0` records the per-file hashes in the cache instead, for the reasons in
[REQ-2444] (from docs/spec/config.md, high). The schema keeps it because a lock
either binary wrote has to round-trip through the other (from
docs/spec/config.md, high). The alternative was hashing the tarball only, which
lost because a cache mutated after extraction would verify, and the record
expects nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CONFIG-021` in `docs/spec/config.md`.

## REQ-1222

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`meta` MUST record the version that wrote the file and an RFC 3339 timestamp.

`v0.1.0` declares both fields and sets neither, so every lock it has ever
written carries two empty strings (from docs/spec/config.md, high). Filling them
is a deliberate change, and it is the one place a user can see which binary last
touched their lock, which matters most during a cutover, when two of them share
a configuration directory (from docs/spec/config.md, high). The alternative was
leaving both fields empty, as `v0.1.0` does, which lost because during a cutover
two binaries share a lock, and which one wrote it is the first thing anybody
asks; revisit it if the cutover is over and nothing reads it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-022` in `docs/spec/config.md`.

## REQ-1223

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A lock file written by `v0.2.0` from the same resolution as `v0.1.0` MUST be
byte-identical outside the `meta` table, including key order and table order.

A lock `v0.1.0` wrote is checked in beside the resolver test that reproduces it
(from docs/spec/config.md, high). `meta` is excluded because it is the one table
the two binaries are meant to disagree about, and everything a run depends on,
versions, sources, hashes, commits and packages, is inside the comparison (from
docs/spec/config.md, high). The alternative was comparing the whole file, `meta`
included, which lost because `meta` is the one table the two binaries are meant
to disagree about; revisit it if `meta` stops being written (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Its evidence is the fixtures in `crates/meowctl-module/tests/fixtures/`, because
nothing can run `v0.1.0` since the Go tree and the compatibility corpus were
deleted (from CLAUDE.md parity_is_the_contract, high). The byte-identity rule
covers `deps.lock` and not the package locks, which `v0.1.0` writes with
`toml.NewEncoder` and nothing reads back, so only their structure has to
round-trip (from docs/spec/config.md, high).

Migrated from `R-CONFIG-023` in `docs/spec/config.md`.

## REQ-1224

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`deps.local.lock` MUST have the same schema as `deps.lock`.

The alternative was one lock with a scope column, which lost because `v0.1.0`
keeps them separate and `.gitignore`s the local one; revisit it if parity is
abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-024` in `docs/spec/config.md`, its first obligation.

## REQ-1225

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`pkgs.lock` and `pkgs.local.lock` MUST record the packages declared by every
component whose `install` or `upgrade` ran, per manager.

`v0.1.0` writes the declared constraint as both `requested` and `installed`,
because nothing interrogates the manager afterwards (from docs/spec/config.md,
high). The file is a record of what is managed, not of what was resolved, and
stating otherwise invites somebody to trust it for reproducing an environment
(from docs/spec/config.md, high). The alternative was one `pkgs.lock`, which
lost because a machine-local component's packages would land in the shared,
committed file; revisit it if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-025` in `docs/spec/config.md`, its first obligation.

## REQ-1226

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run that declared no packages MUST leave both `pkgs.lock` and
`pkgs.local.lock` alone.

The alternative was replacing the file each run, which lost because a package a
component stopped declaring would vanish silently, and the file is the only
record that it was ever managed, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-026` in `docs/spec/config.md`, its first obligation.

## REQ-1227

- class: non-functional
- status: withdrawn
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replaced by REQ-1223.

`pkgs.lock` and `pkgs.local.lock` MUST NOT be byte-compared against `v0.1.0`.

Withdrawn during onboarding: this obliges the test suite and not the system, so
no behaviour can verify it, and [REQ-1223]'s reason now says that byte-identity
covers `deps.lock` and not the package locks (from docs/spec/config.md, high).

`internal/lock/write.go` writes `deps.lock` by hand, in the layout [REQ-1223]
freezes, while `writePkgsLockFile` hands these two to `toml.NewEncoder` (from
docs/spec/config.md, high). They are two different writers, and nothing reads
either package lock back, not even `v0.1.0`, which writes them and never opens
them again, so what matters is that the structure round-trips (from
docs/spec/config.md, high). The alternative was holding these byte-exact too,
which lost because `v0.1.0` writes them with a different encoder than
`deps.lock`, and nothing reads either back; revisit it if something starts
reading a package lock (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-027` in `docs/spec/config.md`.

## REQ-1230

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`installed.lock` MUST record each installed component with the fingerprint of
the module it was installed from, under schema version 2.

The alternative was recording names only, which lost because that is schema 1,
and a module bump couldn't be detected, and the record expects nothing to
reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-030` in `docs/spec/config.md`.

## REQ-1231

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The schema version 1 form of `installed.lock`, a bare `components = [names]`
array, MUST still parse, with every version treated as unknown.

`installedLock.versionMap` in `internal/cli/apply.go` handles both, and a user
upgrading from an earlier build has the older form on disk (from
docs/spec/config.md, high). The alternative was requiring version 2, which lost
because a user upgrading from an earlier build has version 1 on disk and would
see a parse error; revisit it if enough releases pass that nobody has it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-031` in `docs/spec/config.md`.

## REQ-1232

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Writing `installed.lock` MUST always produce schema version 2, sorted by
component name, so the file does not churn between runs.

A sorted file doesn't churn between runs (from docs/spec/config.md, high). The
alternative was preserving input order, which lost because the file churns
between runs and every apply shows a diff, and the record expects nothing to
reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-032` in `docs/spec/config.md`.

## REQ-1233

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module's fingerprint MUST be its resolved semver version for a registry
module, its commit SHA for a GitHub module, and its integrity hash when neither
is available. `moduleFingerprint` is the fallback chain.

The chain exists so that a module bumped without a version change still
invalidates (from docs/spec/config.md, high). The alternative was using the
version alone, which lost because a GitHub module re-synced to a new commit
keeps its version and wouldn't invalidate, and the record expects nothing to
reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-033` in `docs/spec/config.md`.

## REQ-1240

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`state.toml` MUST hold `schema_version`, a `last_run` table, a
`completed_components` array, and an optional `repo_url`, matching
`internal/state/state.go`.

The alternative was a richer state file, which lost because the file is shared
with `v0.1.0`; revisit it if the Go tree is deleted (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-040` in `docs/spec/config.md`.

## REQ-1241

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `state.toml` whose `schema_version` is higher than this build understands MUST
be reported as written by a newer meowctl.

`v0.1.0` ignores the field entirely, which means an older binary silently
rewrites a newer file and loses whatever it didn't understand (from
docs/spec/config.md, high). The alternative was ignoring `schema_version`, as
`v0.1.0` does, which lost because an older binary silently drops what it didn't
understand; revisit it if the two binaries stop sharing a config directory (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-041` in `docs/spec/config.md`, its first obligation.

## REQ-1242

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`last_run` MUST record the phase set, the start time in UTC, whether the run
completed, and the rollback outcome.

The alternative was recording less, which lost because `status` exists to report
exactly these four, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-042` in `docs/spec/config.md`.

## REQ-1243

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`completed_components` MUST be append-only within a run.

The alternative was overwriting it per run, which lost because `status` shows
history, and resuming an interrupted run needs the records; revisit it if the
ledger grows enough to need pruning, which `--all` already anticipates (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-043` in `docs/spec/config.md`, its first obligation.

## REQ-1244

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The rollback outcome MUST be one of the empty string, `ok`, `partial`, or
`failed`, matching the `RolledBack` constants and [REQ-2024].

The alternative was a boolean, which lost because the reason given for
[REQ-2024] applies; revisit it if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-044` in `docs/spec/config.md`.

## REQ-1250

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Adding or removing a `component()` declaration in `init.star` or `local.star`
MUST preserve every comment, every blank line, and the formatting of every
statement it does not touch.

The file belongs to the user, and a round trip through a parsed model and a
printer would lose the comments they wrote and the grouping they chose, so the
edit is made to the text at the position the parse reports (from
docs/spec/config.md, high). The alternative was rewriting the file from the
parsed model, which lost because every comment a user wrote disappears on
`meowctl add`, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-050` in `docs/spec/config.md`.

## REQ-1251

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Changing a `dep()` version in `deps.mod` MUST work regardless of the order the
keyword arguments are written in.

`internal/rewrite/rewrite.go` matches a regular expression that requires `name`
before `version` and documents the limitation, so a file a user hand-edited into
the other order is silently not found (from docs/spec/config.md, high). The
alternative was porting the regular expression, which lost because it requires
canonical keyword order and reports "not found" for a declaration that is
plainly there, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-051` in `docs/spec/config.md`, its first obligation.

## REQ-1252

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An edit that finds no matching declaration MUST report it rather than write the
file unchanged.

`AppendComponent` in `internal/rewrite/rewrite.go` can append a duplicate, so
reporting a missed edit is a deliberate change (from docs/spec/config.md, high).
The alternative was writing the file unchanged, as `AppendComponent` can, which
lost because that is a silent no-op, or a duplicate declaration, and the record
expects nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CONFIG-052` in `docs/spec/config.md`.

## REQ-1253

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Removing the last `component()` from a file MUST leave a valid file rather than
an empty one, because the next `add` has to have somewhere to write.

The next `add` has to have somewhere to write (from docs/spec/config.md, high).
The alternative was allowing an empty file, which lost because `meowctl add`
after `meowctl remove` of the last component would have nothing to parse, and
the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-053` in `docs/spec/config.md`.

## REQ-1260

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A malformed TOML file MUST produce an error naming the file and the line.

The alternative was reporting the parse error as it is, which lost because TOML
errors name an offset, not a file, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-060` in `docs/spec/config.md`, its first obligation.

## REQ-1261

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A lock file that names a module with an integrity hash in a form [REQ-1004]
rejects MUST fail to parse rather than be treated as unverified.

The alternative was accepting an unparseable hash as unverified, which lost
because a module would load without verification and nothing would say so, and
the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-061` in `docs/spec/config.md`.

## REQ-1262

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A write that fails MUST leave the file it was replacing intact; see [REQ-1403]
and [REQ-1431].

A write that fails partway would leave a lock or state file the next run can't
parse and no previous file to fall back on (from
docs/design/0.2.0-requirement-tradeoffs.md:62, high). The atomic rename
[REQ-1403] requires is what provides this, so no separate mechanism is needed
(from docs/design/0.2.0-execution-plan.md:147-150 and
https://github.com/meowshed/meowctl/pull/67, high).

Migrated from `R-CONFIG-062` in `docs/spec/config.md`.

## REQ-1263

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Two concurrent runs writing the same file MUST NOT interleave into a corrupt
result.

The atomic rename gives this, and nothing depends on a lock (from
docs/spec/config.md, high). The alternative was taking a lock file, which lost
because the atomic rename already gives it, and a lock adds a stale-lock failure
mode; revisit it if two runs need to coordinate beyond file writes (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-063` in `docs/spec/config.md`.

## REQ-1264

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`.hook-error` MUST hold an RFC 3339 timestamp on the first line and the failure
on the second.

It is a flag rather than a log: each failure replaces the last, because what a
user needs is the reason their shell has no integration now, not a history of
every spawn since it broke (from docs/spec/config.md, high). The alternative was
appending each failure to a log, which lost because a shell spawn happens
hundreds of times a day, and what a user needs is why it is broken now; revisit
it if diagnosing a failure that only happens sometimes becomes the need (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-064` in `docs/spec/config.md`, its first obligation.

## REQ-1300

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An absent `init.star` MUST be an error.

The alternative was treating every absent file as an error, which lost because a
first run has no lock and no state, and erroring makes `init` the only working
command, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-003` in `docs/spec/config.md`, its second obligation.

## REQ-1301

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A configuration directory holding `meowctl.star` but no `init.star` MUST exit
with the configuration code.

The alternative was reading `meowctl.star` as a fallback, which lost because
that is a compatibility shim for a rename, carried forever; revisit it if the
rename is old enough that nobody has the old layout (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-004` in `docs/spec/config.md`, its second obligation.

## REQ-1302

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The parser this component uses to edit a declaration and `meowctl-starlark` MUST
use the same dialect.

A second implementation of the language is a second set of semantics, and the
two drift (from docs/spec/config.md, high). This component parses the files only
for [REQ-1250] and [REQ-1251], which change one declaration without disturbing
the rest of the file, and parsing to locate a statement isn't evaluating it
(from docs/spec/config.md, high). A file one accepts and the other rejects would
mean `meowctl add` succeeding on a configuration that then fails to apply, so
the dialect is named in both crates and a test runs one file through both (from
docs/spec/config.md, high). The alternative was parsing `init.star` with a small
parser, which lost because that makes two grammars for one language, and the
second is always slightly wrong, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-010` in `docs/spec/config.md`, its second obligation.

## REQ-1303

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Reading a `deps.mod` that breaks either rule MUST fail, naming the entry.

`internal/modfile/modfile.go` refuses both at parse time, with "version and
source are mutually exclusive", "exactly one of version or source is required",
and the same pair for `replace` (from docs/spec/config.md, high). An earlier
draft enforced the rule only in `meowctl dep add`, so a hand-written `deps.mod`
carrying both parsed, and the module then resolved from whichever field the
resolver reached for first (from docs/spec/config.md, high). [REQ-1210] merged
the separate `dep()` grammars of `deps.mod` and `init.star`, and the validation
had to move with the merge rather than be dropped in it (from
docs/spec/config.md, high). The alternative was allowing both and preferring
one, which lost because a `dep()` with both is ambiguous about where it came
from and the lock can't say, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-012` in `docs/spec/config.md`, its second obligation.

## REQ-1304

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The header comment of a written `deps.mod`, which names the file `meowctl.mod`,
MUST be reproduced as it is.

The header `v0.1.0` writes names the file `meowctl.mod`, which the rename to
`deps.mod` left behind (from docs/spec/config.md, high). The file is compared
byte for byte, and correcting the header is a `0.3.0` change that costs a corpus
rebaseline and buys a comment nobody reads (from docs/spec/config.md, high). The
alternative was correcting the header, which names the pre-rename `meowctl.mod`,
which lost because the file is compared byte for byte, and fixing a stale
comment costs a corpus rebaseline and buys nothing a user reads; revisit it if
the Go tree is deleted (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-014` in `docs/spec/config.md`, its second obligation.

## REQ-1305

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `deps.lock` module entry MUST carry `version`, `source`, `integrity`, `files`,
and optionally `commit-sha`, `replaced`, and `path`, under exactly those key
names and in that order.

The alternative was a cleaner schema, which lost because the schema is shared
with `v0.1.0`, and a key rename is a broken lock for anyone with both binaries;
revisit it if the Go tree is deleted and a migration ships (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-020` in `docs/spec/config.md`, its second obligation.

## REQ-1306

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `github-modules` entry MUST carry `commit` and `integrity`.

The alternative was a cleaner schema, which lost because the schema is shared
with `v0.1.0`, and a key rename is a broken lock for anyone with both binaries;
revisit it if the Go tree is deleted and a migration ships (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-020` in `docs/spec/config.md`, its third obligation.

## REQ-1307

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `packages` entry is keyed by manager, then by package, and MUST carry
`requested`, `installed`, and optionally `note`.

The alternative was a cleaner schema, which lost because the schema is shared
with `v0.1.0`, and a key rename is a broken lock for anyone with both binaries;
revisit it if the Go tree is deleted and a migration ships (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-020` in `docs/spec/config.md`, its fourth obligation.

## REQ-1308

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`deps.local.lock` MUST be read as an overlay: an entry present in both wins from
the local file.

The alternative was one lock with a scope column, which lost because `v0.1.0`
keeps them separate and `.gitignore`s the local one; revisit it if parity is
abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-024` in `docs/spec/config.md`, its second obligation.

## REQ-1309

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component declared in `local.star` MUST have its packages recorded in the
local file rather than the shared one. `appendPkgsLock` in
`internal/cli/apply.go` is the split.

`v0.1.0` writes the declared constraint as both `requested` and `installed`,
because nothing interrogates the manager afterwards (from docs/spec/config.md,
high). The file is a record of what is managed, not of what was resolved, and
stating otherwise invites somebody to trust it for reproducing an environment
(from docs/spec/config.md, high). The alternative was one `pkgs.lock`, which
lost because a machine-local component's packages would land in the shared,
committed file; revisit it if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-025` in `docs/spec/config.md`, its second obligation.

## REQ-1310

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run that declared some packages MUST merge into what is in `pkgs.lock` and
`pkgs.local.lock` rather than replacing it.

The alternative was replacing the file each run, which lost because a package a
component stopped declaring would vanish silently, and the file is the only
record that it was ever managed, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-026` in `docs/spec/config.md`, its second obligation.

## REQ-1311

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An entry for a package no component declares any more MUST survive.

The alternative was replacing the file each run, which lost because a package a
component stopped declaring would vanish silently, and the file is the only
record that it was ever managed, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-026` in `docs/spec/config.md`, its third obligation.

## REQ-1312

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `state.toml` whose `schema_version` is higher than this build understands MUST
NOT be overwritten.

`v0.1.0` ignores the field entirely, which means an older binary silently
rewrites a newer file and loses whatever it didn't understand (from
docs/spec/config.md, high). The alternative was ignoring `schema_version`, as
`v0.1.0` does, which lost because an older binary silently drops what it didn't
understand; revisit it if the two binaries stop sharing a config directory (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-041` in `docs/spec/config.md`, its second obligation.

## REQ-1313

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`completed_components` MUST record the phase, the component, and a UTC timestamp
for each entry.

The alternative was overwriting it per run, which lost because `status` shows
history, and resuming an interrupted run needs the records; revisit it if the
ledger grows enough to need pruning, which `--all` already anticipates (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-043` in `docs/spec/config.md`, its second obligation.

## REQ-1314

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The editor MUST parse the file rather than match text.

`internal/rewrite/rewrite.go` matches a regular expression that requires `name`
before `version` and documents the limitation, so a file a user hand-edited into
the other order is silently not found (from docs/spec/config.md, high). The
alternative was porting the regular expression, which lost because it requires
canonical keyword order and reports "not found" for a declaration that is
plainly there, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-051` in `docs/spec/config.md`, its second obligation.

## REQ-1315

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A malformed TOML file MUST exit with the configuration code; see [REQ-1030].

The alternative was reporting the parse error as it is, which lost because TOML
errors name an offset, not a file, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-060` in `docs/spec/config.md`, its second obligation.

## REQ-1316

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`.hook-error` MUST be written with mode `0o600`.

It is a flag rather than a log: each failure replaces the last, because what a
user needs is the reason their shell has no integration now, not a history of
every spawn since it broke (from docs/spec/config.md, high). The alternative was
appending each failure to a log, which lost because a shell spawn happens
hundreds of times a day, and what a user needs is why it is broken now; revisit
it if diagnosing a failure that only happens sometimes becomes the need (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CONFIG-064` in `docs/spec/config.md`, its second obligation.

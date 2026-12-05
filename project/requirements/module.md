---
artifact: requirements
topic: module
revised: 2026-12-05
---

# Module

## REQ-2401

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Version selection MUST be Minimal Version Selection over the dependency graph,
selecting for each module the maximum version any path requires.

`internal/mvs/mvs.go` is the algorithm (from docs/spec/module.md, high). The
alternative was a SAT solver, or newest-wins, which lost because MVS gives a
reproducible answer a user can predict by reading their manifests, where a
solver gives a better answer nobody can predict; revisit if a constraint appears
that MVS cannot express (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-001` in `docs/spec/module.md`.

## REQ-2402

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Versions MUST be compared by semver ordering, with the literal `none` ordering
below every valid version.

The alternative was lexicographic ordering, which lost because `v0.10.0` would
sort below `v0.9.0`, and the table names no condition that would reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Lexicographic ordering
is how a resolution silently picks an older module, and `none` ordering lowest
is how a module with no requirement drops out of a build list (from
crates/meowctl-module/src/version.rs:132-133 and :150-151, high).

Migrated from `R-MODULE-002` in `docs/spec/module.md`.

## REQ-2403

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dependency declaring a version that is not valid semver MUST fail resolution
naming the module and the version, rather than being skipped or treated as
`none`.

The alternative was to skip an unparseable version, which lost because a typo
silently drops a dependency, and the table names no condition that would reverse
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-003` in `docs/spec/module.md`.

## REQ-2404

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A resolution MUST be deterministic.

The alternative was to let map-iteration order leak, which lost because it gives
a lock file that differs between machines for the same manifests, and the table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-004` in `docs/spec/module.md`, its first obligation.

## REQ-2405

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cycle in the dependency graph MUST terminate rather than loop.

`v0.1.0` guards this by not re-expanding a module at a version it has already
visited (from docs/spec/module.md, high). The alternative was to trust manifests
to be acyclic, which lost because a cycle in a third-party module hangs the
tool, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-005` in `docs/spec/module.md`.

## REQ-2410

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A registry module MUST be resolved through the registry index, which lists each
module's versions, tarball URLs, and integrity hashes.

The alternative was to fetch modules by URL only, which lost because the index
is what makes MVS possible, since it lists the versions; revisit if registry
modules are dropped (from docs/design/0.2.0-requirement-tradeoffs.md, high). A
sync whose every dependency is local or on GitHub doesn't fetch the index,
because a machine with no network still has to be able to run (from
crates/meowctl-module/tests/syncing.rs:577-579, high).

Migrated from `R-MODULE-010` in `docs/spec/module.md`.

## REQ-2411

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A GitHub module MUST be named `github:owner/repo@ref`, where the ref is a tag or
a branch.

The alternative was to pin to the ref, which lost because a branch moves, and
two machines get different code from one lock, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-011` in `docs/spec/module.md`, its first obligation.

## REQ-2412

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A GitHub module's transitive dependencies MUST be read from its own manifest and
walked, so an aggregate module brings its dependencies with it.

The alternative was to ignore the transitive dependencies of GitHub modules,
which lost because an aggregate module would resolve to itself and break, and
the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-012` in `docs/spec/module.md`.

## REQ-2413

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Fetching MUST use HTTPS.

`v0.1.0` fetches a tarball over pure-Go HTTPS (from docs/spec/module.md, high).
The alternative was to shell out to `git`, which lost because a machine being
bootstrapped may not have `git`, which is exactly when `init <repo>` runs;
revisit if `git` becomes a hard prerequisite anyway (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-013` in `docs/spec/module.md`, its first obligation.

## REQ-2420

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`replace(name, path)` MUST serve every file for that module from the local
directory, skipping fetch, cache, and integrity verification.

The alternative was to verify a local replacement, which lost because a local
checkout is edited constantly, and hashing it means re-locking on every save,
and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-020` in `docs/spec/module.md`, its first obligation.

## REQ-2421

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`replace(name, source)` MUST resolve the module from the replacement source.

The alternative was to skip verification for a fork too, which lost because a
remote fork is remote input, and the `replace` says where to fetch and not that
the fork is trusted, and the table names no condition that would reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-021` in `docs/spec/module.md`, its first obligation.

## REQ-2422

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An override in `deps.local.mod` MUST win over the same module in `deps.mod`,
because the local file is how one machine differs from the rest.

The alternative was to merge the two, which lost because a machine-local
override exists to differ from the committed manifest; revisit if parity is
abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-022` in `docs/spec/module.md`.

## REQ-2430

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every fetched tarball MUST be verified against the integrity hash from the index
before it is extracted.

`v0.1.0` checks the tarball against the index hash when it downloads one and
from then on evaluates whatever is in the cache directory, so anything that can
write to `~/.cache` can change what a hook runs (from docs/spec/module.md,
high). The alternative was to verify the tarball only, which lost because
per-file hashes are what make a mutated cache detectable, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-030` in `docs/spec/module.md`, its first obligation.

## REQ-2431

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hash mismatch MUST fail with the module code.

The alternative was to warn and continue, which lost because a hash mismatch is
either corruption or tampering, and both want a stop, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The module code is the one
[REQ-1030] gives a failed integrity check (from
crates/meowctl-common/src/error.rs:24-25, medium).

Migrated from `R-MODULE-031` in `docs/spec/module.md`, its first obligation.

## REQ-2432

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Extraction MUST preserve the executable bit from the tar entry, deriving the
on-disk mode as `0o644` or `0o755`.

`v0.1.0` fixed this in `fix: correct module updates`, and getting it wrong
breaks every component that executes a file it shipped (from
docs/spec/module.md, high). The alternative was a fixed mode, which lost because
every component shipping a script would break, and `v0.1.0` fixed this once
already, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-032` in `docs/spec/module.md`.

## REQ-2433

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Extraction MUST reject an entry whose path escapes the module root.

A tarball is remote input (from docs/spec/module.md, high). The alternative was
to trust the tar, which lost because a remote tarball could write outside the
module root, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-033` in `docs/spec/module.md`.

## REQ-2434

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Extraction MUST drop a single top-level directory when every entry in the
archive is inside one.

A release tarball, which is what every entry in the published registry points
at, holds `MODULE.meow` at its root, while a GitHub archive from
`github.com/<owner>/<repo>/archive/<ref>.tar.gz` holds
`repo-<commit>/MODULE.meow` (from docs/spec/module.md, high). `v0.1.0` extracts
both as they come and then looks for `<cache>/MODULE.meow`, so for a `github:`
dependency it reads no transitive dependencies and serves every file from a path
one directory above where the files are (from docs/spec/module.md, high). The
alternative was to extract the archive as it comes, as `v0.1.0` does, which lost
because every entry of a GitHub archive is under `repo-<commit>/`, so every file
of a `github:` module sits one directory below where the loader looks; revisit
if a module ships one top-level directory on purpose (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-034` in `docs/spec/module.md`, its first obligation.

## REQ-2440

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module MUST be cached under the cache directory keyed by name and by resolved
version, or by commit SHA for a GitHub module; see [REQ-1021].

The alternative was one cache entry per module, which lost because two
configurations on one machine at different versions would fight, and the table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-040` in `docs/spec/module.md`.

## REQ-2441

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cached module whose per-file hashes match what was recorded at extraction MUST
be used without a network request.

The alternative was to re-fetch always, which lost because every shell spawn
that triggers resolution would hit the network, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-041` in `docs/spec/module.md`.

## REQ-2442

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cached module whose files do not match the recorded hashes MUST be re-fetched
rather than used, because the cache is not authoritative.

The alternative was to treat a mismatch as an error, which lost because the
common cause is a truncated cache from a killed process and not tampering;
revisit if tampering becomes a realistic threat here (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The table marks this row as
argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-042` in `docs/spec/module.md`, its first obligation.

## REQ-2443

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Resolution MUST work offline when every module in the lock is cached and
verified.

A shell hook that triggers a resolution on a machine with no network is
otherwise a hang (from docs/spec/module.md, high). `v0.1.0` reaches the network
whenever a module is absent from the lock and never says that a fully locked,
fully cached configuration must not, which matters for `meowctl hook shell` on
every shell spawn (from docs/spec/module.md, high). The alternative was to
require the network, which lost because `meowctl hook shell` hangs on a plane,
and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The table marks this row as
argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-043` in `docs/spec/module.md`.

## REQ-2444

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The cache record MUST be written inside the cache directory under a name that
cannot be loaded as a module file.

The alternative was to put the per-file hashes in the `files` table of
`deps.lock`, which lost because `v0.1.0` never writes that table and replaces an
entry wholesale, so the hashes would vanish on its next run, and filling it ends
the byte-identical lock; revisit if `v0.1.0` is no longer installed anywhere
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The table marks this
row as argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-044` in `docs/spec/module.md`, its first obligation.

## REQ-2445

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The cache MUST be populated during a dry run.

A dry run has to evaluate a configuration's modules to produce a plan at all,
and a machine with a cold cache could otherwise produce none (from
docs/spec/module.md, high). The cache is meowctl's own storage and not the
user's configuration, so filling it is not a change `--dry-run` promises not to
make; see REQ-3411 (from docs/spec/module.md, high). The alternative was to
refuse to fetch under `--dry-run`, which lost because a cold machine could then
produce no plan at all, which is the case a dry run is for; revisit if the cache
becomes user state and stops being meowctl's (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-045` in `docs/spec/module.md`.

## REQ-2450

- class: functional
- status: superseded
- revised: 2026-10-31
- elaborates:
- verification: behavioural

A module already present in the lock MUST be used at the locked version without
running selection again. Selection runs when a module is absent, or when the
caller asked to ignore the lock.

The alternative was to re-resolve every run, which lost because resolution would
vary with what the registry published today, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-050` in `docs/spec/module.md`.

## REQ-2451

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Syncing MUST write the full resolution: version, source, integrity, and commit
SHA where applicable.

The per-file hashes go to the cache record and not to the lock; REQ-2430 says
why (from docs/spec/module.md, high). The alternative was to record the version
only, which lost because a cache could not be verified and a GitHub ref could
not be pinned, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-051` in `docs/spec/module.md`.

## REQ-2452

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Syncing `deps.mod` and `deps.local.mod` MUST produce their own lock files.

The alternative was one lock for both, which lost because a machine-local module
would land in the committed lock; revisit if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-052` in `docs/spec/module.md`, its first obligation.

## REQ-2453

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An upgrade MUST clear the locked version for the named modules and re-resolve
them, leaving the rest of the lock untouched.

The alternative was to re-resolve everything on upgrade, which lost because
`meowctl dep upgrade one-module` would move every other version too, and the
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-053` in `docs/spec/module.md`.

## REQ-2454

- class: functional
- status: approved
- revised: 2026-10-31
- elaborates:
- verification: behavioural
- supersedes: [REQ-2450]

A module already present in the lock MUST be used at the locked version
without running selection again, unless the manifest pins a different exact
version, which is resolved in its place. Selection also runs when a module is
absent, or when the caller asked to ignore the lock.

The lock keeps an unpinned or `latest` dependency still, so resolution doesn't
move with what the registry published today. A changed pin is the user asking
for that version: `v0.1.0`'s `syncOneDep` in
`internal/starlark/loader/registry.go` resolves the version `deps.mod` names on
every sync, and REQ-2450, which this supersedes, kept the stale locked version.

## REQ-2460

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A registry index that cannot be fetched MUST fail with the module code.

A module that can't be fetched is the failure the module exit code exists for,
so a script can tell it from a configuration mistake; see [REQ-1030] (from
docs/spec/common.md, high).

Migrated from `R-MODULE-060` in `docs/spec/module.md`, its first obligation.

## REQ-2461

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module named in `deps.mod` but absent from the index MUST be reported by name,
distinguished from a version of it that does not exist.

The alternative was one "not found" for both, which lost because a module that
does not exist and a version that does not exist need different fixes, and the
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-061` in `docs/spec/module.md`.

## REQ-2462

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A requirement no version satisfies MUST name the module and the constraint.

The alternative was to report "resolution failed", which lost because the user
has to bisect their manifests to find which constraint, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-062` in `docs/spec/module.md`.

## REQ-2463

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A fetch interrupted partway MUST NOT leave a partial tarball or a partially
extracted module that a later run would treat as cached; see [REQ-1431].

`v0.1.0` extracts straight into the cache directory, so an interrupted
extraction leaves a directory that `os.Stat` finds and every later run treats as
a complete module (from docs/spec/module.md, high). Extracting beside it and
renaming makes the directory's existence mean what the code already assumes it
means (from docs/spec/module.md, high). Extraction stages into a sibling
directory and renames it into place (from
https://github.com/meowshed/meowctl/pull/67, high). The alternative was to
leave the partial extraction, which lost because a later run treats it as
cached and evaluates half a module, and the table names no condition that
would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-063` in `docs/spec/module.md`.

## REQ-2464

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `replace` pointing at a path that does not exist MUST fail naming the path,
not fall back to fetching the original.

The alternative was to fall back to fetching the original, which lost because a
typo in a `replace` path would silently use upstream, which is the opposite of
what was asked, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-064` in `docs/spec/module.md`.

## REQ-2500

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The same graph MUST produce the same build list in the same order on every run
and on every machine.

The alternative was to let map-iteration order leak, which lost because it gives
a lock file that differs between machines for the same manifests, and the table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-004` in `docs/spec/module.md`, its second obligation.

## REQ-2501

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A GitHub module MUST be resolved to the commit SHA that ref pointed to at
resolution time.

The alternative was to pin to the ref, which lost because a branch moves, and
two machines get different code from one lock, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-011` in `docs/spec/module.md`, its second obligation.

## REQ-2502

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The SHA MUST be recorded so later fetches are reproducible; see [REQ-1220].

The alternative was to pin to the ref, which lost because a branch moves, and
two machines get different code from one lock, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-011` in `docs/spec/module.md`, its third obligation.

## REQ-2503

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Fetching MUST NOT shell out to `git`.

`v0.1.0` fetches a tarball over pure-Go HTTPS, and a machine being bootstrapped
may not have `git` yet (from docs/spec/module.md, high). The alternative was to
shell out to `git`, which lost because a machine being bootstrapped may not have
`git`, which is exactly when `init <repo>` runs; revisit if `git` becomes a hard
prerequisite anyway (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-013` in `docs/spec/module.md`, its second obligation.

## REQ-2504

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The lock entry for a `replace(name, path)` MUST record that the module is
replaced and where it points; see [REQ-1220].

The alternative was to verify a local replacement, which lost because a local
checkout is edited constantly, and hashing it means re-locking on every save,
and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-020` in `docs/spec/module.md`, its second obligation.

## REQ-2505

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`replace(name, source)` MUST verify its integrity normally: a remote fork is not
more trusted than the original.

The alternative was to skip verification for a fork too, which lost because a
remote fork is remote input, and the `replace` says where to fetch and not that
the fork is trusted, and the table names no condition that would reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-021` in `docs/spec/module.md`, its second obligation.

## REQ-2506

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every extracted file MUST be verified against its recorded per-file hash before
it is evaluated.

`v0.1.0` checks the tarball against the index hash when it downloads one and
from then on evaluates whatever is in the cache directory, so anything that can
write to `~/.cache` can change what a hook runs (from docs/spec/module.md,
high). The per-file hashes are recorded in the cache beside the extracted files,
because `v0.1.0` never writes the `files` table of `deps.lock` and its writer
replaces a whole entry, so filling that table would break the byte-identical
lock REQ-1223 requires and lose the hashes the first time a `v0.1.0` binary
rewrote the entry (from docs/spec/module.md, high). The hashes say whether the
cache still holds what was extracted, and that question is answerable where the
cache is (from docs/spec/module.md, high). The alternative was to verify the
tarball only, which lost because per-file hashes are what make a mutated cache
detectable, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-030` in `docs/spec/module.md`, its second obligation.

## REQ-2507

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hash mismatch MUST name the module, the expected hash, and the actual one.

The alternative was to warn and continue, which lost because a hash mismatch is
either corruption or tampering, and both want a stop, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-031` in `docs/spec/module.md`, its second obligation.

## REQ-2508

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hash mismatch MUST NOT leave the extracted files in the cache.

The alternative was to warn and continue, which lost because a hash mismatch is
either corruption or tampering, and both want a stop, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-031` in `docs/spec/module.md`, its third obligation.

## REQ-2509

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Extraction MUST drop nothing when the entries are not all inside one top-level
directory.

The condition is exact and not a count of components, so the only module this
changes is one that ships one top-level directory and nothing beside it, and the
registry holds none (from docs/spec/module.md, high). The alternative was to
extract the archive as it comes, as `v0.1.0` does, which lost because every
entry of a GitHub archive is under `repo-<commit>/`, so every file of a
`github:` module sits one directory below where the loader looks; revisit if a
module ships one top-level directory on purpose (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-034` in `docs/spec/module.md`, its second obligation.

## REQ-2510

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cache with no record at all MUST be treated the same way as one whose files do
not match: the module was extracted by something that did not write one, and
what it holds is unknown.

A cache populated by `v0.1.0` has no per-file record, so meowctl re-fetches it
once (from docs/spec/module.md, high). The alternative was to treat a mismatch
as an error, which lost because the common cause is a truncated cache from a
killed process and not tampering; revisit if tampering becomes a realistic
threat here (from docs/design/0.2.0-requirement-tradeoffs.md, high). The table
marks this row as argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-042` in `docs/spec/module.md`, its second obligation.

## REQ-2511

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The cache record MUST cover the tarball's integrity as well as the per-file
hashes.

`v0.1.0` writes half of the record already, as the `.sri` sidecar that carries
the tarball hash (from docs/spec/module.md, high). The alternative was to put
the per-file hashes in the `files` table of `deps.lock`, which lost because
`v0.1.0` never writes that table and replaces an entry wholesale, so the hashes
would vanish on its next run, and filling it ends the byte-identical lock;
revisit if `v0.1.0` is no longer installed anywhere (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The table marks this row as
argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-044` in `docs/spec/module.md`, its second obligation.

## REQ-2512

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: judgement
- verifier: person

`v0.1.0` writes half of the cache record already, as the `.sri` sidecar that
carries the tarball hash, and the format here MUST keep the `.sri` sidecar
readable by `v0.1.0`: the two binaries share one cache.

The per-file hashes go in a second file beside the sidecar, which `v0.1.0`
ignores (from docs/spec/module.md, high). The alternative was to put the
per-file hashes in the `files` table of `deps.lock`, which lost because `v0.1.0`
never writes that table and replaces an entry wholesale, so the hashes would
vanish on its next run, and filling it ends the byte-identical lock; revisit if
`v0.1.0` is no longer installed anywhere (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The table marks this row as
argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

A reviewer holds this by comparing the sidecar `v0.2.0` writes against the
format `v0.1.0` recorded, because nothing can run `v0.1.0` since the Go tree and
the compatibility corpus were deleted (from CLAUDE.md parity_is_the_contract,
high).

Migrated from `R-MODULE-044` in `docs/spec/module.md`, its third obligation.

## REQ-2513

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module in both `deps.mod` and `deps.local.mod` MUST resolve independently in
each.

The alternative was one lock for both, which lost because a machine-local module
would land in the committed lock; revisit if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-052` in `docs/spec/module.md`, its second obligation.

## REQ-2514

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A registry index that cannot be fetched MUST say whether the failure was the
network, the status code, or the parse.

The alternative was one error for every index failure, which lost because the
user cannot tell a network outage from a bad registry URL, and the table names
no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-MODULE-060` in `docs/spec/module.md`, its second obligation.

## REQ-2540

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `github://` load whose ref resolves to no commit MUST fail with the module
exit code, naming the repository and the ref and saying that the ref wasn't
found.

The code and the message then tell a typo in the ref apart from an unreachable
or rate-limited API, as [REQ-2461] does for a registry module.

Added during onboarding from the failure-path research; the shipped binary exits
3 and reports only `answered HTTP 422` (from
crates/meowctl-module/src/github.rs:78-103, high).

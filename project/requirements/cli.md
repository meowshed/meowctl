---
artifact: requirements
topic: cli
revised: 2026-12-07
---

# Cli

## REQ-3401

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The command set MUST be exactly what `newRootCmd` in `internal/cli/root.go`
registers: `init`, `apply`, `add`, `remove`, `upgrade`, `verify`, `update`,
`status`, `doctor`, `check`, `hook`, `shell`, `self-update`, `version`, the
`dep` group, and shell completions.

The alternative was to drop a command nobody uses, which lost because a removed
command breaks a script and the project has no usage data (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The record says to revisit
once the Go tree is deleted and 0.3.0 opens the surface; the Go tree is gone, so
only the second half is still open (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-001` in `docs/spec/cli.md`.

## REQ-3402

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `dep` group MUST carry `list`, `add`, `remove`, `upgrade`, `sync`, and
`tidy`.

The alternative was to flatten `dep` into top-level commands, which lost because
it adds six more top-level commands to `--help`; revisit if parity is abandoned
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-002` in `docs/spec/cli.md`.

## REQ-3403

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`init` with no argument MUST scaffold a config directory.

The alternative was separate `init` and `bootstrap` commands, which lost because
`v0.1.0` merged them on purpose and splitting them adds a command back; revisit
if parity is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-003` in `docs/spec/cli.md`, its first obligation.

## REQ-3404

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--config` MUST override the config directory resolution in [REQ-1020].

The alternative was to take the config directory from the environment only,
which lost because a flag is what a script uses for a one-off run, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-004` in `docs/spec/cli.md`, its first obligation.

## REQ-3405

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Each lifecycle command MUST accept `--dry-run`, `--verbose` and `--no-rollback`.

The lifecycle commands are `apply`, `add`, `upgrade`, `remove`, `update` and
`verify`, which are the commands that call `addLifecycleFlags` in
`internal/cli/lifecycle.go` (from docs/spec/cli.md, high). An earlier draft put
`--dry-run` on each mutating command and the other flags on `apply` alone, and
the implementation followed it: five commands shipped without `--no-rollback`,
two without `--force`, and `verify` without `--dry-run` (from docs/spec/cli.md,
high). The alternative was a global `--dry-run`, which lost because a dry run
means nothing for `status` or `version`, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-005` in `docs/spec/cli.md`, its first obligation.

## REQ-3406

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--format json` MUST be available on every command.

In `v0.1.0` JSON output is a hand-written special case on `doctor` (from
docs/spec/cli.md, high). The alternative was to keep `--json` on two commands,
which lost because every other command would stay unscriptable, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-006` in `docs/spec/cli.md`, its first obligation.

## REQ-3410

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `FileSystem`, the `Executor`, and the sink MUST be constructed here, once,
from the parsed flags, and passed down. No crate below constructs one; see
[REQ-1414].

Here is the `meowctl-cli` crate (from docs/spec/cli.md, high). The alternative
was to construct effects where they are used, which lost because a crate below
would then know about flags, which is how `internal/cli` became the god-package,
and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-010` in `docs/spec/cli.md`.

## REQ-3411

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--dry-run` MUST select `DryRunFs`, and a dry-run `Executor` for each phase that
runs.

The alternative was to pass `dry_run` down, which lost because that is what
`v0.1.0` does and the branch was missed once, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The missed branch shipped as
`fix(apply): dry-run claimed work that the runner skips` (from CLAUDE.md, high).

The command line selects `DryRunFs` and always passes `RealExecutor`, and the
engine builds the dry-run executor per phase, because only the engine knows the
phase; see REQ-3034 (from crates/meowctl-cli/src/run.rs:246-261, high).
Onboarding reworded the source's "and the read-only `Executor`", which claimed
the command line picks the executor. In the shipped binary a dry run runs no
phase, so no dry-run executor is built; BUG-0020 records that (from
crates/meowctl-cli/src/run/commands.rs:449-455, high).

Migrated from `R-CLI-011` in `docs/spec/cli.md`, its first obligation.

## REQ-3412

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Commands MUST be constructed per invocation.

`v0.1.0` holds `var RootCmd = newRootCmd()`, a package-level value built at init
time, which makes the command tree shared mutable state between tests (from
docs/spec/cli.md, high). The alternative, a package-level command tree, lost
because tests share mutable state and depend on order, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-012` in `docs/spec/cli.md`.

## REQ-3413

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The version string MUST come from the build rather than from variables patched
by linker flags.

The alternative was to reproduce the `-ldflags` patching, which lost because a
build outside the mise task reports `dev` silently, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-013` in `docs/spec/cli.md`, its first obligation.

## REQ-3414

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The binary MUST install a handler for interruption and suspension that finishes
the sink before the process stops, so the cursor is restored; see [REQ-3223].

The handler belongs in the binary because a signal arrives at the process, and a
sink that installed one would be a library taking a process-wide resource (from
docs/spec/cli.md, high). The alternative was to let the sink install its own
handler, which lost because a library taking a process-wide resource surprises
every other caller and two sinks would fight over it, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-014` in `docs/spec/cli.md`.

## REQ-3415

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--no-rollback` on `verify` MUST be accepted.

The alternative was to refuse `--no-rollback` on `verify`, which lost because
`v0.1.0` accepts it and a script passing it everywhere would break on one
command, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-015` in `docs/spec/cli.md`, its first obligation.

## REQ-3416

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--ignore-lock` MUST be accepted.

Dropping the flag would break a script that passes it (from docs/spec/cli.md,
high). The alternative was to drop the flag or implement it, which lost because
dropping it breaks a script that passes it and implementing it is behaviour
neither binary has ever had; revisit if somebody needs to resolve without the
lock (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-016` in `docs/spec/cli.md`, its first obligation.

## REQ-3420

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every command MUST write through the sink.

The alternative was to print directly where convenient, which lost because a
stray print corrupts the live region, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-020` in `docs/spec/cli.md`, its first obligation.

## REQ-3421

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`shell <shell>` MUST emit its integration snippet to stdout, because the output
is evaluated by the shell.

This is the one command whose stdout is a machine interface (from
docs/spec/cli.md, high). The alternative was to route the snippet through the
sink's formatting, which lost because the shell evaluates this output and
decoration is a syntax error, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-021` in `docs/spec/cli.md`, its first obligation.

## REQ-3422

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run MUST render the `Plan`.

The alternative was to print a summary, which lost because the plan is the whole
point of a dry run, and the trade-off record names no condition that reverses it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-022` in `docs/spec/cli.md`, its first obligation.

## REQ-3430

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Mapping an error to an exit code MUST happen here and only here, using the
taxonomy in [REQ-1030].

Here is the `meowctl-cli` crate (from docs/spec/cli.md, high). The alternative
was to map at the error site, which lost because a crate below would then know
about exit codes, and the trade-off record names no condition that reverses it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-030` in `docs/spec/cli.md`.

## REQ-3431

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error carrying a source span MUST be rendered as a diagnostic showing the
file, the line, and the offending source text; see [REQ-2240].

The alternative was to print the message, which lost because the M0 spike showed
the span is available and the caret rendering costs nothing, and the trade-off
record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-031` in `docs/spec/cli.md`.

## REQ-3432

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A usage error MUST print usage and exit 2.

The alternative was to always print usage on error, which lost because a wall of
flags buries the real error, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-032` in `docs/spec/cli.md`, its first obligation.

## REQ-3433

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error MUST go to stderr.

The alternative was to write errors to stdout, which lost because
`meowctl dep list | grep` would ingest the error text, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-033` in `docs/spec/cli.md`, its first obligation.

## REQ-3450

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command that needs a configuration and is run outside one MUST say so and
suggest `meowctl init`, rather than reporting a missing file.

`apply`, `add`, `remove`, `upgrade`, `verify`, `update` and the `dep`
subcommands that write all need a configuration and refuse without one (from
docs/spec/cli.md, high). The alternative was to report the missing file, which
lost because "no such file: init.star" tells someone who has not run `init`
nothing, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-050` in `docs/spec/cli.md`, its first obligation.

## REQ-3451

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An interrupt MUST reach the engine, which stops cleanly; see [REQ-3062].

The alternative was to let the signal kill the process, which lost because the
sentinel would be left unflushed and the terminal unrestored, and the trade-off
record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-051` in `docs/spec/cli.md`, its first obligation.

## REQ-3452

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unknown command or flag MUST exit 2 with the usage error.

The alternative was to exit 1, which lost because scripts tell a usage mistake
apart from a failure, and the trade-off record names no condition that reverses
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-052` in `docs/spec/cli.md`, its first obligation.

## REQ-3453

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A second interrupt MUST stop the process at once, with the default disposition.

A user who has asked twice is not asking for a tidier stop: the first interrupt
asks the run to finish what it is doing and stop, and if that takes longer than
they will wait, the second has to work, because a process that swallows its own
interrupt is one nobody can stop (from docs/spec/cli.md, high). The process dies
from the second interrupt, which is where the shell's 130 comes from, as it does
under `v0.1.0` (from docs/spec/cli.md, high). The alternative was to let the
first interrupt be the only one, which lost because a run that will not stop
when asked twice is one nobody can stop, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

No test sends a second interrupt yet, since `tests/interrupt.rs:42-86` sends
one; the evidence still missing is the two-interrupt test [REQ-2252] also needs
(from tests/interrupt.rs:42-86, high).

Migrated from `R-CLI-053` in `docs/spec/cli.md`.

## REQ-3454

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run that stopped because it was interrupted MUST say so.

The alternative was to exit zero, since nothing failed, which lost because a
script would read a stopped apply as a finished one and go on to the next step,
and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-054` in `docs/spec/cli.md`, its first obligation.

## REQ-3460

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`hook` MUST accept `shell` and `login` and no other phase.

`hook <phase>` is what a shell runs on every spawn, through the snippet
`meowctl shell <shell>` emits (from docs/spec/cli.md, high). The alternative was
to accept every phase name, which lost because `hook install` would run an
install from a shell prompt, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-060` in `docs/spec/cli.md`, its first obligation.

## REQ-3461

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`hook` MUST run the named phase for every discovered component, in graph order.

`hook <phase>` is what a shell runs on every spawn, through the snippet
`meowctl shell <shell>` emits (from docs/spec/cli.md, high). The alternative was
to render the run as any other command does, which lost because a glyph or an
indent on stdout is a command the shell tries to run, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-061` in `docs/spec/cli.md`, its first obligation.

## REQ-3462

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failure to evaluate a component or to run a hook MUST be recorded in
`.hook-error`.

The flag file is how the failure stays visible without being fatal (from
docs/spec/cli.md, high). The alternative was to exit non-zero so the failure is
visible, which lost because every shell spawn would report an error and a login
shell that fails is a machine you cannot log into; revisit if `hook` stops being
the command a shell runs (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-062` in `docs/spec/cli.md`, its first obligation.

## REQ-3463

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run in which nothing failed MUST remove `.hook-error`.

The alternative was to leave the flag until something clears it, which lost
because a fixed configuration would keep warning, and a warning that is always
there is read as noise; the trade-off record names no condition that reverses it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-063` in `docs/spec/cli.md`.

## REQ-3464

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`status` and `doctor` MUST report the flag when it is present.

The flag is `.hook-error` (from docs/spec/cli.md, high). The alternative was to
say nothing and let the user find the file, which lost because a shell silently
missing its integration is exactly what nobody thinks to look for, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-064` in `docs/spec/cli.md`, its first obligation.

## REQ-3465

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`hook` MUST NOT journal what a hook does.

A `shell` hook that writes is misusing the phase, and a rollback on a shell
spawn would undo the previous one (from docs/spec/cli.md, high). The alternative
was to journal a runtime hook like any other phase, which lost for that reason
and because the phase cannot write anyway; revisit if a runtime hook gains a
mutating method (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-065` in `docs/spec/cli.md`, its first obligation.

## REQ-3470

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST NOT install a binary it has not verified.

`v0.1.0` does not verify: `runSelfUpdate` fetches a release asset over HTTPS and
renames it over `os.Executable()` with no check of any kind, so anything that
can answer for the download URL replaces the user's `meowctl` (from
docs/spec/cli.md, high). This is the one place the parity constraint does not
reach, because reproducing it would ship the weakness on purpose in a binary
that already knows how to verify a download (from docs/spec/cli.md, high). The
alternative was to reproduce `v0.1.0`, which lost for that reason, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-070` in `docs/spec/cli.md`, its first obligation.

## REQ-3471

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

A release MUST publish `checksums.sri`, one line per asset, each
`<sri>  <asset name>`.

A release with no checksums is a release that cannot be verified (from
docs/spec/cli.md, high). A tag matching `v*` runs
`.github/workflows/release.yml`, which builds four targets and publishes
`checksums.sri` (from CLAUDE.md, high). The alternative was to update from a
release with no checksums, unverified, which lost because a release nothing can
be verified against is not one that needs no verification, and that reading is
how the check gets skipped; the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

No test reads the release workflow; the evidence still missing is a test in
`crates/meowctl-release/tests/` asserting that `.github/workflows/release.yml`
uploads `checksums.sri` (from .github/workflows/release.yml, high).

Migrated from `R-CLI-071` in `docs/spec/cli.md`, its first obligation.

## REQ-3472

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST ask for the latest release.

The alternative was to update to whatever the tag says, which lost because
replacing a binary with itself is work, risk and a false claim to have done
something, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-072` in `docs/spec/cli.md`, its first obligation.

## REQ-3473

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The asset MUST be the one named for this platform.

The alternative was to report a missing asset as a fetch that failed, which lost
because a user on a platform nobody built for would retry a network that is
fine, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-073` in `docs/spec/cli.md`, its first obligation.

## REQ-3474

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replacing the running binary MUST be atomic: written beside it, made executable,
then renamed over it.

A partial write over the binary leaves a machine with no working `meowctl` and
no way to fetch one (from docs/spec/cli.md, high). The alternative was to write
straight over the running binary, which lost for that reason, and the trade-off
record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Every test runs the path where each step succeeds, and none covers the branch at
`crates/meowctl-cli/src/update.rs:109-114`; the evidence still missing is two
tests in that module's test module that fail the write and then the rename and
assert that the old binary survives and no `.new` file is left (from
crates/meowctl-cli/src/update.rs:138-200, high).

Migrated from `R-CLI-074` in `docs/spec/cli.md`.

## REQ-3475

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST NOT run as part of anything else.

It is the one command that changes the tool rather than the machine, and a run
that updated itself halfway through an apply would finish under a binary that
did not start it (from docs/spec/cli.md, high). The alternative was to let
`apply` update the binary it is running under, which lost for that reason, and
the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-075` in `docs/spec/cli.md`.

## REQ-3476

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`MEOWCTL_RELEASES` MUST override where the latest release is asked for.

The override is for a fork that publishes its own releases, and for the tests: a
release that does not exist yet cannot be asked of GitHub, and a `self-update`
that could only be checked against the real service would be checked once and
then not again (from docs/spec/cli.md, high). The alternative was to hard-code
the releases URL, which lost because a fork could not update from its own
releases and a release that does not exist yet cannot be tested against; the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-076` in `docs/spec/cli.md`.

## REQ-3500

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`init <repo-url>` MUST bootstrap from a public dotfiles repository over HTTPS
with no `git` subprocess.

The alternative was separate `init` and `bootstrap` commands, which lost because
`v0.1.0` merged them on purpose and splitting them adds a command back; revisit
if parity is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-003` in `docs/spec/cli.md`, its second obligation.

## REQ-3501

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--verbose` MUST be available on every command.

`v0.1.0` declares `--verbose` as a global flag on the root command (from
https://github.com/meowshed/meowctl/issues/15 and
https://github.com/meowshed/meowctl/pull/16, medium). The confidence is medium
because `v0.1.0`'s `addLifecycleFlags` also declares it on the six lifecycle
commands (from https://github.com/meowshed/meowctl/pull/83, medium). A flag that
works on one command and not another is one nobody remembers (from
crates/meowctl-cli/tests/surface.rs:64-65, high).

Migrated from `R-CLI-004` in `docs/spec/cli.md`, its second obligation.

## REQ-3502

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`apply`, `add` and `upgrade` MUST additionally accept `--force` and
`--ignore-lock`, matching `v0.1.0`.

These are the three commands that call `addInstallFlags` in
`internal/cli/lifecycle.go` (from docs/spec/cli.md, high). An earlier draft put
`--dry-run` on each mutating command and the other flags on `apply` alone, and
the implementation followed it: five commands shipped without `--no-rollback`,
two without `--force`, and `verify` without `--dry-run` (from docs/spec/cli.md,
high). The alternative was a global `--dry-run`, which lost because a dry run
means nothing for `status` or `version`, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-005` in `docs/spec/cli.md`, its second obligation.

## REQ-3503

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--format json` MUST select `JsonSink`; see [REQ-3232].

The alternative was to keep `--json` on two commands, which lost because every
other command would stay unscriptable, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-006` in `docs/spec/cli.md`, its second obligation.

## REQ-3504

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--json` MUST remain accepted as an alias on `doctor` and `status`, which are
the two commands that had it.

The alternative was to keep `--json` on two commands, which lost because every
other command would stay unscriptable, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CLI-006` in `docs/spec/cli.md`, its third obligation.

## REQ-3505

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

Code below `meowctl-cli` MUST NOT consult the dry-run flag except to construct
an effect implementation or to report the flag to a hook.

The alternative was to pass `dry_run` down, which lost because that is what
`v0.1.0` does and the branch was missed once, and the trade-off record names no
condition that reverses it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The missed branch shipped as
`fix(apply): dry-run claimed work that the runner skips` (from CLAUDE.md, high).

The engine reads its `Settings::dry_run` in two places: `effects_for` wraps the
executor in a `DryRunExecutor` built for the phase, and `capabilities` copies
the flag into `ctx.dry_run` (from
crates/meowctl-engine/src/runner.rs:382 and :567, high). Both are allowed,
because the first constructs an implementation, which REQ-3034 requires, and
the second fills an attribute the `v0.1.0` surface requires, so a boolean has
to reach `ctx` whatever carries it (from docs/spec/ctx.md:30, high). ADR-0004
records the verdict.

Onboarding narrowed the wording from forbidding `--dry-run` to be passed down as
a boolean, which parity makes impossible to meet literally; the property it
protects is that no code asks whether this is a dry run while it does work
(from CLAUDE.md, high).

Migrated from `R-CLI-011` in `docs/spec/cli.md`, its second obligation.

## REQ-3506

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

Code below `meowctl-cli` MUST NOT branch on the dry-run flag while it performs
an effect; see [REQ-2814].

Choosing an effect implementation from the flag, as the engine does once per
phase, is not such a branch; REQ-3505 names the two uses allowed (from
crates/meowctl-engine/src/runner.rs:382, high). A new `if dry_run` anywhere in
the tree is a review finding (from CLAUDE.md, high). The alternative was to
pass `dry_run` down, which lost because that is what `v0.1.0` does and the
branch was missed once, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
missed branch shipped as
`fix(apply): dry-run claimed work that the runner skips` (from CLAUDE.md,
high).

Migrated from `R-CLI-011` in `docs/spec/cli.md`, its third obligation.

Onboarding reworded the source's "No ... MUST" to MUST NOT, because the record's
check refuses a negated subject, and then narrowed it to branching while an
effect is performed, so the engine's per-phase choice of executor satisfies it.

## REQ-3507

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The version string MUST report the version, the target, the commit, and the
build date, in the form `internal/version/version.go` produces.

The version string format is part of the surface read from `internal/version/`
for parity with `v0.1.0` (from docs/spec/cli.md, high). The alternative was to
reproduce the `-ldflags` patching, which lost because a build outside the mise
task reports `dev` silently, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-013` in `docs/spec/cli.md`, its second obligation.

## REQ-3508

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--no-rollback` on `verify` MUST change nothing.

`verify` runs one read-only phase, which journals nothing, so there is never
anything to undo; see [REQ-1012] (from docs/spec/cli.md, high). The alternative
was to refuse `--no-rollback` on `verify`, which lost because `v0.1.0` accepts
it and a script passing it everywhere would break on one command, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-015` in `docs/spec/cli.md`, its second obligation.

## REQ-3509

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--ignore-lock` MUST change nothing, which is what `v0.1.0` does.

`v0.1.0` declares the flag in `internal/cli/lifecycle.go:110` and reads it
nowhere: `IgnoreLock` is set on `runConfig` and no code path consults it (from
docs/spec/cli.md, high). Implementing it would be new behaviour and would need
its own requirement (from docs/spec/cli.md, high). The alternative was to drop
the flag or implement it, which lost because dropping it breaks a script that
passes it and implementing it is behaviour neither binary has ever had; revisit
if somebody needs to resolve without the lock (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-016` in `docs/spec/cli.md`, its second obligation.

## REQ-3510

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

A command MUST NOT write to stdout or stderr directly; the workspace lint denies
it outside this crate, and `meowctl-tui` owns the exception.

The workspace lints `print_stdout` and `print_stderr` hold this, denied
everywhere outside `meowctl-tui` (from CLAUDE.md, high). The alternative was to
print directly where convenient, which lost because a stray print corrupts the
live region, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

The lints catch only the `print!` family, and `meowctl-cli` writes through
`std::io::stdout()` or `std::io::stderr()` at three sites (BUG-0040); the
evidence still missing is a clippy `disallowed-methods` entry for both, allowed
at each site that states its reason (from Cargo.toml and clippy.toml, high).

Migrated from `R-CLI-020` in `docs/spec/cli.md`, its second obligation.

## REQ-3511

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The sink MUST render the integration snippet verbatim.

This is the one command whose stdout is a machine interface (from
docs/spec/cli.md, high). The alternative was to route the snippet through the
sink's formatting, which lost because the shell evaluates this output and
decoration is a syntax error, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-021` in `docs/spec/cli.md`, its second obligation.

## REQ-3512

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run MUST report every skip with its reason; see [REQ-3052].

The alternative was to print a summary, which lost because the plan is the whole
point of a dry run, and the trade-off record names no condition that reverses it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-022` in `docs/spec/cli.md`, its second obligation.

## REQ-3513

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failure in the work MUST NOT print usage, because a wall of flags on top of a
real error buries it.

The alternative was to always print usage on error, which lost because a wall of
flags buries the real error, and the trade-off record names no condition that
reverses it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-032` in `docs/spec/cli.md`, its second obligation.

## REQ-3514

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error MUST NOT corrupt a piped stdout.

The alternative was to write errors to stdout, which lost because
`meowctl dep list | grep` would ingest the error text, and the trade-off record
names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-033` in `docs/spec/cli.md`, its second obligation.

## REQ-3515

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command that needs a configuration and is run outside one MUST exit with the
configuration code.

`apply`, `add`, `remove`, `upgrade`, `verify`, `update` and the `dep`
subcommands that write all need a configuration and refuse without one (from
docs/spec/cli.md, high). The alternative was to report the missing file, which
lost because "no such file: init.star" tells someone who has not run `init`
nothing, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-050` in `docs/spec/cli.md`, its second obligation.

## REQ-3516

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command that only reports MUST NOT refuse.

`status` in an empty directory says no runs are recorded and exits zero, and
`dep list` prints an empty list; both are answers to the question asked (from
docs/spec/cli.md, high). The alternative was to report the missing file, which
lost because "no such file: init.star" tells someone who has not run `init`
nothing, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-050` in `docs/spec/cli.md`, its third obligation.

## REQ-3517

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The sink MUST restore the terminal on the way out; see [REQ-3223].

The alternative was to let the signal kill the process, which lost because the
sentinel would be left unflushed and the terminal unrestored, and the trade-off
record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-051` in `docs/spec/cli.md`, its second obligation.

## REQ-3518

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unknown command MUST suggest the nearest command when one is close.

A mistyped command is the most common usage error, and naming the nearest one
lets the user correct it without reading `--help` (inferred during onboarding,
since no source states a reason, low). The source also named an unknown flag,
but clap suggests a flag and not a command for one, and the test holds only the
command half, so [REQ-3590] carries the flag half (from
crates/meowctl-cli/tests/surface.rs:290-304, high).

Migrated from `R-CLI-052` in `docs/spec/cli.md`, its second obligation.

## REQ-3519

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run that stopped because it was interrupted MUST exit with the general code.

Not zero, because the command did not do what was asked, and a script that
treats an interrupted `apply` as a successful one goes on to the next step (from
docs/spec/cli.md, high). Not a code of its own either, because [REQ-1030] fixes
the four codes `v0.1.0` defines and says "and no others" (from docs/spec/cli.md,
high). The alternative was to exit zero, since nothing failed, which lost
because a script would read a stopped apply as a finished one and go on to the
next step, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-054` in `docs/spec/cli.md`, its second obligation.

## REQ-3520

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unsupported phase MUST exit 2 with the usage error, naming the two that work;
see [REQ-1013].

The alternative was to accept every phase name, which lost because
`hook install` would run an install from a shell prompt, and the trade-off
record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-060` in `docs/spec/cli.md`, its second obligation.

## REQ-3521

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`hook` MUST write what `ctx.emit` contributed to stdout and nothing else.

A decorated line would be evaluated by the shell (from docs/spec/cli.md, high).
The alternative was to render the run as any other command does, which lost
because a glyph or an indent on stdout is a command the shell tries to run, and
the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-061` in `docs/spec/cli.md`, its second obligation.

## REQ-3522

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failure to evaluate a component or to run a hook MUST NOT change the exit
code, which stays 0.

A shell that cannot start is worse than a shell that starts without its
integration: the failure is a configuration error the user fixes when
convenient, and the alternative is a terminal that reports an error on every
prompt and a login that fails (from docs/spec/cli.md, high). `v0.1.0` made the
same choice (from docs/spec/cli.md, high). The alternative was to exit non-zero
so the failure is visible, which lost because every shell spawn would report an
error and a login shell that fails is a machine you cannot log into; revisit if
`hook` stops being the command a shell runs (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-062` in `docs/spec/cli.md`, its second obligation.

## REQ-3523

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`status` MUST say that the hook run failed and where to look.

The alternative was to say nothing and let the user find the file, which lost
because a shell silently missing its integration is exactly what nobody thinks
to look for, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-064` in `docs/spec/cli.md`, its second obligation.

## REQ-3524

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`doctor` MUST render the text recorded in `.hook-error`.

The alternative was to say nothing and let the user find the file, which lost
because a shell silently missing its integration is exactly what nobody thinks
to look for, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-064` in `docs/spec/cli.md`, its third obligation.

## REQ-3525

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`status` and `doctor` MUST use the warning level, which is what a reader scans
for.

`v0.1.0` writes the `status` line to stderr so that `meowctl status | ...` stays
clean, and that does not carry over: a sink owns its destination and writes one
stream, and splitting one command across two would make the live region and the
JSON stream disagree about what the command said (from docs/spec/cli.md, high).
The line is a warning in the stream instead, inside the terminal output
carve-out; see [REQ-3232] (from docs/spec/cli.md, high). The alternative was to
say nothing and let the user find the file, which lost because a shell silently
missing its integration is exactly what nobody thinks to look for, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-064` in `docs/spec/cli.md`, its fourth obligation.

## REQ-3526

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`hook` MUST NOT roll back.

A `shell` hook that writes is misusing the phase, and a rollback on a shell
spawn would undo the previous one (from docs/spec/cli.md, high). The alternative
was to journal a runtime hook like any other phase, which lost for that reason
and because the phase cannot write anyway; revisit if a runtime hook gains a
mutating method (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-065` in `docs/spec/cli.md`, its second obligation.

## REQ-3527

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST check the integrity of what it downloaded against a checksum
the release publishes.

[REQ-1005] and [REQ-2430] are the rule everything else meowctl downloads already
follows (from docs/spec/cli.md, high). `v0.1.0` does not verify: `runSelfUpdate`
fetches a release asset over HTTPS and renames it over `os.Executable()` with no
check of any kind, so anything that can answer for the download URL replaces the
user's `meowctl` (from docs/spec/cli.md, high). This is the one place the parity
constraint does not reach, because reproducing it would ship the weakness on
purpose in a binary that already knows how to verify a download (from
docs/spec/cli.md, high). The alternative was to reproduce `v0.1.0`, which lost
for that reason, and the trade-off record names no condition that reverses it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-070` in `docs/spec/cli.md`, its second obligation.

## REQ-3528

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST refuse rather than replace the running binary when the
download and the published checksum disagree; see [REQ-1005] and [REQ-2430].

`v0.1.0` does not verify: `runSelfUpdate` fetches a release asset over HTTPS and
renames it over `os.Executable()` with no check of any kind, so anything that
can answer for the download URL replaces the user's `meowctl` (from
docs/spec/cli.md, high). This is the one place the parity constraint does not
reach, because reproducing it would ship the weakness on purpose in a binary
that already knows how to verify a download (from docs/spec/cli.md, high). The
alternative was to reproduce `v0.1.0`, which lost for that reason, and the
trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-070` in `docs/spec/cli.md`, its third obligation.

## REQ-3529

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST refuse to proceed when `checksums.sri` is absent.

Treating a release with no checksums as one that needs no verification is the
weakness the self-update requirements exist to close (from docs/spec/cli.md,
high). The alternative was to update from a release with no checksums,
unverified, which lost because a release nothing can be verified against is not
one that needs no verification, and that reading is how the check gets skipped;
the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-071` in `docs/spec/cli.md`, its second obligation.

## REQ-3530

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST compare the tag of the latest release with the running
version.

The alternative was to update to whatever the tag says, which lost because
replacing a binary with itself is work, risk and a false claim to have done
something, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-072` in `docs/spec/cli.md`, its second obligation.

## REQ-3531

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST report being up to date and change nothing when the tag and
the running version match.

The alternative was to update to whatever the tag says, which lost because
replacing a binary with itself is work, risk and a false claim to have done
something, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-072` in `docs/spec/cli.md`, its third obligation.

## REQ-3532

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A release with no asset for this platform MUST say which platform was looked for
and where the release is, rather than reporting a network failure.

The alternative was to report a missing asset as a fetch that failed, which lost
because a user on a platform nobody built for would retry a network that is
fine, and the trade-off record names no condition that reverses it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CLI-073` in `docs/spec/cli.md`, its second obligation.

## REQ-3540

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A network failure during `self-update` MUST leave the running binary unchanged.

A user whose update failed still needs a working `meowctl` to retry.

Added during onboarding from the failure-path research; the shipped command
writes nothing until all three requests succeed and the checksum matches (from
crates/meowctl-cli/src/update.rs:33-77, high).

## REQ-3541

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failed `init <repo-url>` MUST leave the configuration directory as it was
before the command.

Half a configuration is worse than none, because the next `apply` runs it, and
with `--force` the leftovers merge into the old tree.

Added during onboarding from the failure-path research; the shipped command
writes nothing when the fetch fails, but writes the archive straight into the
root, so a later failure leaves files behind (from
crates/meowctl-cli/src/run/writing.rs:260-315 and
crates/meowctl-module/src/archive.rs:115-128, high).

## REQ-3542

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When `hook` can't record or clear `.hook-error`, it MUST say so on stderr.

The exit code has to stay 0 [REQ-3522], so one line on stderr naming the path is
the only channel left, and stderr doesn't corrupt the shell code `eval` reads
from stdout.

Added during onboarding from the failure-path research; the shipped command
drops a failed write silently and turns a failed removal into exit 3 (from
crates/meowctl-cli/src/run/commands.rs:541-558, high).

## REQ-3543

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A replacement of the running binary that fails at any step MUST remove the
staged file.

A staged binary left beside the real one takes over 10 MB and is never cleaned
up, because each run stages under a new process identifier. It is a separate
record from [REQ-3474] so each holds one obligation.

Added during onboarding from the failure-path research; the shipped
`put_in_place` removes the staged file when the rename fails and leaves it when
making it executable fails (from crates/meowctl-cli/src/update.rs:103-117,
high).

## REQ-3570

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Each release MUST publish a binary for `x86_64-unknown-linux-gnu`,
`aarch64-apple-darwin`, `x86_64-apple-darwin` and `x86_64-pc-windows-msvc`.

These are the platforms meowctl ships to, and no other requirement names them;
only per-platform behaviour such as REQ-1023, REQ-1501 and REQ-3473 does (from
.github/workflows/release.yml:23-30, high). `self-update` picks the asset for
the running platform, so a release missing one of these fails `self-update`
there; see REQ-3532 (from crates/meowctl-release, medium).

Added during onboarding from the research on decision 5; the shipped release
workflow builds the four targets, and CI tests only the first (from
.github/workflows/ci.yml:70, high).

## REQ-3571

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

`meowctl hook shell` MUST NOT open a network connection or start an
asynchronous runtime.

`meowctl hook shell` runs on every shell spawn, so whatever it starts is paid
for thousands of times a day, and the plan lists startup cost as a goal for
that reason (from docs/design/0.2.0-rust-rewrite.md:27-28 and
docs/design/0.2.0-decisions.md:132-135, high).

Added during onboarding from the research on decision 8; ADR-0008 trades
against this and no requirement stated it (from docs/design/0.2.0-decisions.md
§2, high). The shipped binary has no
asynchronous runtime in its dependency tree (from Cargo.lock, high).

## REQ-3572

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`self-update` MUST allow its binary download to take up to 5 minutes end to end.

`v0.1.0` downloaded the release through `http.DefaultClient`, which has no
timeout at all, so an unbounded wait was its behaviour (from
`git show v0.1.0:internal/cli/selfupdate.go` lines 44 and 69, high). A release
binary is 8 to 9 MB, so the shared 30-second bound fails any link slower than
about 2.5 Mbit/s (from `gh release view v0.1.0`, high; the rate is arithmetic on
those sizes). Five minutes is the bound `v0.1.0` gives `ctx.download`, the other
large transfer, and keeps a stalled download from hanging a terminal forever
(from `git show v0.1.0:internal/ctx/methods.go` line 840, medium).

Added during onboarding to answer which timeout `self-update` gets (BUG-0022).

## REQ-3590

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unknown flag MUST suggest the nearest flag when one is close.

A mistyped flag is corrected the same way as a mistyped command [REQ-3518]
(inferred during onboarding, low). No test holds it yet, because
`crates/meowctl-cli/tests/surface.rs:299-304` checks only that an unknown flag
is a usage error; the evidence still missing is a test there asserting the
suggestion (from crates/meowctl-cli/tests/surface.rs:299-304, high).

Added during onboarding from the research on thin requirements, which split it
from the flag half of `R-CLI-052`; the shipped code keeps clap's default
`suggestions` feature (from Cargo.toml:45, high).

## REQ-3592

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-3400
- verification: behavioural

A lifecycle command whose run finishes without a failure MUST end its output
with one line saying that it finished and how many components did work.

A run whose last phase has nothing to do ends on that phase's heading, which
reads as a run that stopped. A person who pasted such an output on 2026-12-05
couldn't tell that the run had finished (ADR-0060).

## REQ-3600

- class: functional
- status: approved
- revised: 2026-12-07
- elaborates: SPC-3400
- verification: behavioural

Every shell that evaluates the integration snippet `shell <shell>` emits MUST
run `hook shell` once, including a shell started from another shell that
already evaluated it.

A child process inherits its parent's environment but not the functions, the
prompt and the hooks that `hook shell` defines, so a shell that skips the hook
starts without them (BUG-0120). Running it once per shell, and not once per
evaluation, keeps a configuration file that evaluates the snippet twice from
running every component's `shell` hook twice.

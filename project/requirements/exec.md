---
artifact: requirements
topic: exec
revised: 2026-12-05
---

# Exec

## REQ-1601

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Executor` MUST cover running a command to completion and resolving a command
name on `PATH`.

Nothing else spawns a process (from docs/spec/exec.md, high). The alternative
was to let crates spawn processes directly, which lost because dry-run and test
injection would then have no single place to live (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-001` in `docs/spec/exec.md`.

## REQ-1602

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command MUST be built from a program name and an argument list, never from a
shell string.

`v0.1.0` does the same, and it is what keeps a component's arguments from being
reinterpreted by a shell that the component author did not know was there (from
docs/spec/exec.md, high). The alternative was to accept a shell string, which
lost because a component's arguments would get reinterpreted by a shell its
author did not know was there (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a component needs shell syntax, which it can get today by
invoking a shell explicitly (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-002` in `docs/spec/exec.md`.

## REQ-1603

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The result MUST carry stdout, stderr, and the exit code separately.

`v0.1.0` returns a struct with exactly these three fields from `ctx.run`, and
component code branches on `exit_code`, so the shape is load bearing; see
REQ-2820 (from docs/spec/exec.md, high). The alternative was to return combined
output, which lost because component code branches on `exit_code` and reads
`stderr` separately today (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if parity with `v0.1.0` is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-003` in `docs/spec/exec.md`.

## REQ-1604

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A non-zero exit MUST NOT be an error.

It is a result the caller inspects (from docs/spec/exec.md, high). An error is
reserved for a command that could not be started or whose output could not be
read (from docs/spec/exec.md, high). The alternative was to treat a non-zero
exit as an error, which lost because every interrogation hook would have to
catch it, and `brew list` exiting 1 is information (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-004` in `docs/spec/exec.md`.

## REQ-1605

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The environment MUST be the parent environment merged with per-call overrides,
with the override winning.

`mergeRunEnv` in `internal/ctx/methods.go` is the behaviour (from
docs/spec/exec.md, high). The alternative was to replace the environment, which
lost because a hook would lose `PATH` and every tool with it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-005` in `docs/spec/exec.md`.

## REQ-1606

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Resolving a name on Windows MUST also try the extensions `PATHEXT` names, in the
order it names them, falling back to `.COM;.EXE;.BAT;.CMD` when it is unset.

A component asks for `git`, and on Windows the file is `git.exe` (from
docs/spec/exec.md, high). Every shell there resolves this way and a user who has
put a `.ps1` on `PATHEXT` expects it to count (from docs/spec/exec.md, high). On
every other platform the name is the file, and nothing is appended (from
docs/spec/exec.md, high). The alternative was to try the bare name only, which
lost because every program on Windows would report as missing, since the file is
`git.exe` (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Its tests run only on a Windows host: CI runs on Linux only and `mise run
check-windows` only compiles, so the evidence still missing is a Windows CI job
(from CLAUDE.md, high).

Migrated from `R-EXEC-006` in `docs/spec/exec.md`.

## REQ-1610

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`RealExecutor` MUST spawn the process.

`RealExecutor` is the implementation the binary constructs for a real run, so a
process is spawned there or nowhere, and `DryRunExecutor` and the scripted
executor stand in for it in a dry run and in tests (from
https://github.com/meowshed/meowctl/pull/58, high). No alternative was
considered, because it is the baseline (from
docs/design/0.2.0-requirement-tradeoffs.md:89, high).

Migrated from `R-EXEC-010` in `docs/spec/exec.md`.

## REQ-1611

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DryRunExecutor` MUST run a command issued from a read-only phase.

The read-only phases are in REQ-1012, and the phase is what decides, because an
`install_check` hook that cannot ask `brew list` what is installed reports a
plan built on nothing (from docs/spec/exec.md, high). `validCheckPhases` in
`internal/ctx/methods.go` is the same set for the same reason (from
docs/spec/exec.md, high). The alternative was to refuse every subprocess in a
dry run, which lost because check hooks interrogate the system and refusing
makes their plan empty (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if a read-only phase is found to mutate (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-011` in `docs/spec/exec.md`, its first obligation.

## REQ-1612

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A test executor MUST be able to answer a scripted set of commands.

`v0.1.0` offers `RunFunc` for exactly this, and it is the only injection point
the Go tree has (from docs/spec/exec.md, high). The alternative was integration
tests with real commands, which lost because every engine test would need `brew`
installed (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-012` in `docs/spec/exec.md`, its first obligation.

## REQ-1620

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A process's output MUST reach the caller as `ProcessOutput` events carrying the
stream and the line, in addition to being accumulated for the result.

A sink decides how to show it; see REQ-3221 (from docs/spec/exec.md, high). The
alternative was to buffer output and hand it back at the end, which lost because
a long install shows nothing until it finishes (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-020` in `docs/spec/exec.md`.

## REQ-1621

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An interactive command MUST emit `TerminalRequested` before it starts and
`TerminalReleased` after it exits.

The sink stands down for the duration (from docs/spec/exec.md, high). The
alternative was to let the executor suspend the renderer, which lost because
that is `SuspendOutput`, which REQ-1622 forbids (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-021` in `docs/spec/exec.md`.

## REQ-1622

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

`meowctl-exec` MUST NOT know what a renderer is.

This is defect #11: in `v0.1.0` the hand-off is
`SuspendOutput func() (resume func())`, passed into `ctx.Capabilities` so that a
Starlark builtin can reach back into the terminal renderer (from
docs/spec/exec.md, high). The events replace it (from docs/spec/exec.md, high).
The alternative was to port the callback, which lost because it requires the
Starlark layer to hold a renderer concern (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-022` in `docs/spec/exec.md`, its first obligation.

## REQ-1623

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command that is not interactive MUST NOT request the terminal.

Its output is captured and rendered under its component (from docs/spec/exec.md,
high). The alternative was to request the terminal for every command, which lost
because every captured command would tear down the live region (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-023` in `docs/spec/exec.md`.

## REQ-1630

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command that does not exist MUST produce a distinct error naming it, not a
generic spawn failure.

A hook that calls a package manager that is not installed is the common case
(from docs/spec/exec.md, high). The alternative was a generic spawn failure,
which lost because it says "no such file or directory" without the command name,
for the commonest failure there is (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-030` in `docs/spec/exec.md`.

## REQ-1631

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`TerminalReleased` MUST be emitted even when the process fails or the run is
interrupted.

A renderer that never reclaims the terminal leaves the user without a cursor
(from docs/spec/exec.md, high). The alternative was to release the terminal on
the success path only, which lost because a failed interactive hook leaves the
user with no cursor (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-031` in `docs/spec/exec.md`.

## REQ-1632

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Resolving a name on `PATH` MUST return an absent result rather than an error
when nothing matches, because `ctx.which` is how a component asks whether a tool
is present; see REQ-2821.

The alternative was to raise an error when nothing is on `PATH`, which lost
because `ctx.which` is how a component asks whether a tool exists (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-EXEC-032` in `docs/spec/exec.md`.

## REQ-1700

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`DryRunExecutor` MUST NOT run a command issued from any other phase.

The read-only phases are in REQ-1012, and the phase is what decides, because an
`install_check` hook that cannot ask `brew list` what is installed reports a
plan built on nothing (from docs/spec/exec.md, high). `validCheckPhases` in
`internal/ctx/methods.go` is the same set for the same reason (from
docs/spec/exec.md, high). The alternative was to refuse every subprocess in a
dry run, which lost because check hooks interrogate the system and refusing
makes their plan empty (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if a read-only phase is found to mutate (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-011` in `docs/spec/exec.md`, its second obligation.

## REQ-1701

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A test executor MUST fail the test when an unscripted command is run.

`v0.1.0` offers `RunFunc` for exactly this, and it is the only injection point
the Go tree has (from docs/spec/exec.md, high). The alternative was integration
tests with real commands, which lost because every engine test would need `brew`
installed (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-012` in `docs/spec/exec.md`, its second obligation.

## REQ-1702

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

`meowctl-exec` MUST NOT hold a renderer.

This is defect #11: in `v0.1.0` the hand-off is
`SuspendOutput func() (resume func())`, passed into `ctx.Capabilities` so that a
Starlark builtin can reach back into the terminal renderer (from
docs/spec/exec.md, high). The events replace it (from docs/spec/exec.md, high).
The alternative was to port the callback, which lost because it requires the
Starlark layer to hold a renderer concern (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-EXEC-022` in `docs/spec/exec.md`, its second obligation.

## REQ-1703

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: judgement
- verifier: person

`meowctl-exec` MUST NOT take a callback that suspends a renderer.

This is defect #11: in `v0.1.0` the hand-off is
`SuspendOutput func() (resume func())`, passed into `ctx.Capabilities` so that a
Starlark builtin can reach back into the terminal renderer (from
docs/spec/exec.md, high). The events replace it (from docs/spec/exec.md, high).
The alternative was to port the callback, which lost because it requires the
Starlark layer to hold a renderer concern (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

A reviewer of each change to `meowctl-exec` holds this, because a `Box<dyn
Fn()>` parameter needs no dependency a static check could see; the evidence that
would make it static is a test scanning `meowctl-exec`'s public signatures for
`Fn` parameters (from crates/meowctl-exec/Cargo.toml, high).

Migrated from `R-EXEC-022` in `docs/spec/exec.md`, its third obligation.

## REQ-1704

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

The workspace MUST NOT define a type, function, field or trait named
`SuspendOutput`.

This is defect #11: in `v0.1.0` the hand-off is
`SuspendOutput func() (resume func())`, passed into `ctx.Capabilities` so that a
Starlark builtin can reach back into the terminal renderer (from
docs/spec/exec.md, high). The events replace it (from docs/spec/exec.md, high).
The alternative was to port the callback, which lost because it requires the
Starlark layer to hold a renderer concern (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

The source said "anywhere in the tree", which `rg SuspendOutput` fails on the
doc comments at `crates/meowctl-engine/src/runner.rs:9`,
`crates/meowctl-engine/src/lib.rs:6` and `crates/meowctl-exec/src/lib.rs:8` that
explain its absence; the evidence still missing is a scanning test that matches
definitions and skips comments (from crates/meowctl-engine/src/runner.rs:9,
high).

Migrated from `R-EXEC-022` in `docs/spec/exec.md`, its fourth obligation.

## REQ-1770

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A command `DryRunExecutor` does not run MUST return exit code 0 with empty
standard output and standard error.

A hook that branches on failure would otherwise take the failure path for
every command in a dry run and plan a repair that isn't needed (from
https://github.com/meowshed/meowctl/pull/58 and
crates/meowctl-exec/src/dry_run.rs:58-65, high). It elaborates REQ-1700, which
says the command doesn't run and says nothing about what the caller gets back.

Added during onboarding from the research on decision 6; the shipped
`DryRunExecutor` returns `exit_code: Some(0)` with empty output (from
crates/meowctl-exec/src/dry_run.rs:58-65, high).

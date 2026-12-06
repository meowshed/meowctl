---
id: BUG-0100
artifact: bug
status: done
pr: 192
severity: minor
violates: REQ-3592
enters: implement
found: 2026-12-05
revised: 2026-12-05
---

# The line that says a run finished is printed before the run's output

meowctl 0.2.2 prints `install: finished, N components did work` above the plan
and every component line, where REQ-3592 puts it at the end.

## Reproduction

meowctl 0.2.2 at commit `f9db697`, macOS, in a Rex terminal. A configured
machine runs:

```fish
meowctl apply
```

## What the system does

The output's line 453 is `i install: finished, 139 components did work`, and
line 454 is the plan, `install: 142 of 150 component(s)`; the output then ends
on `install_configure (142)` as it did before. `apply` in
`crates/meowctl-cli/src/run/commands.rs` says the line with `Session::say`,
which reaches the sink at once, while the engine's events go to the collected
stream that `run` in `crates/meowctl-cli/src/run.rs` renders after the command
returns.

## What it should do, and why

[REQ-3592] says the line ends the output of a run that finishes without a
failure, so it has to join the collected stream after the run's own events.

## Triage

An approved requirement covers it, so it enters at implement. It is minor:
the line is there, in the wrong place, and the run is unaffected.

## Closed by

`the_finished_line_follows_the_runs_events` in
`crates/meowctl-cli/src/run/commands.rs` sends a run's event and then the line,
and fails if the line reaches the sink first or lands anywhere but last.

## Plan

1. `apply` sends the line through `Session::events`, the collected stream, so
   it renders after the events the run produced. A unit test in
   `crates/meowctl-cli/src/run/commands.rs` sends a run's event and then the
   line through such a stream and checks the line comes last.

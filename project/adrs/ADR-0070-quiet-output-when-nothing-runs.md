---
id: ADR-0070
artifact: adr
status: done
pr: 196
revised: 2026-12-05
addresses: [REQ-3372, REQ-3373]
supersedes: []
---

# 0070. Count the already-completed components, and drop empty phase headings

## Decision

In a run that is not a dry run, the live and plain sinks show the components the
plan skips as already completed as one muted line, such as `150 already done`,
after the plan's heading. A skip for any other reason keeps its own line. A
phase whose heading would say `(0)` prints nothing. A dry run still lists every
skip with its reason. `build_sink` tells the two sinks which kind of run they
render.

Once accepted, an apply with nothing to do prints the plan heading, one count
line and the finished line. A dry run prints what it prints today.

## Why

On 2026-12-05, a second apply on a configured Mac printed 150 lines of
`already done` and three empty headings, `install_check (0)`, `install (0)` and
`install_configure (0)`, before `install: finished, no component had anything
to do`. A line per completed component tells the reader nothing they can act
on, while a line per skip for another reason does: it names a platform or a
filter. REQ-3512 requires every skip with its reason in a dry run, and nothing
requires it in a real run.

REQ-3212 requires every sink that renders a run to render every event, because
a sink that drops a variant makes output depend on where it runs. Both sinks
still handle every event and do the same thing with it, as they already do when
a `NothingToDo` outcome prints nothing (REQ-3111), so the output stays the same
wherever it runs.

## Alternatives

| Option | Better at | Why it lost |
| --- | --- | --- |
| Do nothing | Every skip stays visible in every run | An idle apply is 150 lines that say nothing |
| Count every skip, whatever its reason | Shortest output | Hides a platform or filter skip that a user can act on, which REQ-3052's reason forbids |
| Collapse in the dry run too | One rule for both | Breaks REQ-3512 |

## What it costs

A real run no longer names each completed component, so a reader who wants that
list runs `meowctl apply --dry-run` or `meowctl status`. The sinks gain a flag
that `build_sink` has to set.

## What would reverse it

- A user needs the per-component list in a real run's output, for example in a
  CI log that is the only record of a run.

## Consequences

- SPC-3200 states REQ-3372 and REQ-3373.

## How I will know it was realised

1. Tests in `crates/meowctl-tui/tests/rendering.rs` render a plan with
   completed and other skips through a plain sink for a real run and for a dry
   run, and an empty phase, and hold REQ-3372 and REQ-3373.

## What this does not settle

- The JSON sink, which carries every event as it is.

## Plan

1. `PlainSink` and `LiveSink` in `crates/meowctl-tui` gain
   `summarising_completed`, which counts the plan's already-completed skips on
   one line, and both print no heading for a phase whose total is zero.
   `build_sink` in `crates/meowctl-cli/src/run.rs` turns the count on for a run
   that is not a dry run. REQ-3372, REQ-3373.

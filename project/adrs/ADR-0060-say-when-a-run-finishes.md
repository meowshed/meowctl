---
id: ADR-0060
artifact: adr
status: done
pr: 190
revised: 2026-12-05
addresses: [REQ-3592]
supersedes: []
---

# 0060. End a finished run with one line that says so

## Decision

When `apply`, `upgrade`, `update`, `verify` or `remove` finishes without a
failure, meowctl prints one last line through the sink: the phase set, that it
finished, and how many components did work, such as `install: finished, 12
components did work`. A component counts when one of its hooks succeeded with
something to do. A run that fails or is interrupted ends as it does now.

Once accepted, the end of a run is visible in every output, plain and live. A
dry run still ends with its plan.

## Why

An apply whose last phase has nothing to do ends on that phase's heading,
`install_configure (142)`, with nothing under it, because a component with
nothing to do prints nothing (REQ-3033, REQ-3111). On 2026-12-05 that output was
read as a run that had stopped partway, and only `state.toml` showed it had
finished. `v0.1.0` printed no summary either, so this is new behaviour, not
parity.

## Alternatives

| Option | Better at | Why it lost |
| --- | --- | --- |
| Do nothing | No new output, and parity with `v0.1.0` | A finished run can't be told from a stopped one by its output |
| Print `nothing to do` under every phase where nothing ran | Each phase heading has something under it | Adds a line per phase on every apply, and still says nothing about the run as a whole |
| A new `RunFinished` event that each sink renders | Sinks could style it, and `--format json` could carry it as a typed event | Changes the event set REQ-1040 fixes, for a line that a `Message` already carries |

## What it costs

One more line on every successful run, and a `Message` event in `--format
json` output that a script reading the stream will see.

## What would reverse it

- The sinks gain a typed end-of-run event, which would replace this line.

## Consequences

- SPC-3400 states REQ-3592 in its table of outcomes.

## How I will know it was realised

1. A unit test in `crates/meowctl-cli/src/run/commands.rs` builds the line from
   a report with succeeded, nothing-to-do and repeated components, and holds
   REQ-3592.

## What this does not settle

- What a failed or interrupted run prints, which stays as it is.

## Plan

1. `crates/meowctl-cli/src/run/commands.rs` gains `finished_line`, which counts
   the components with a succeeded hook in a run's report, and `apply` says it
   after it empties the journal, the point where the run is known to have
   finished. REQ-3592.

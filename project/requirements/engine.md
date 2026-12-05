---
artifact: requirements
topic: engine
revised: 2026-12-05
---

# Engine

## REQ-3001

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

Discovery, resolution, planning, and execution MUST be distinct types, so a
stage cannot be entered before the one it depends on has produced its value.

`v0.1.0` expresses the same ordering in comments, which is how "pass one
registers PM handlers" became something a caller can forget (from
docs/spec/engine.md, high). No test case holds it: every engine test walks the
stages in order because each takes what the one before returned, and the
alternative does not compile (from crates/meowctl-engine/tests/running.rs,
high). The alternative was one struct that gains fields as it goes, which lost
because that is `v0.1.0`, where the pass ordering is a comment a caller can
ignore (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if
the stages collapse into one genuinely atomic step (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-001` in `docs/spec/engine.md`.

## REQ-3002

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Plan` MUST be a value computed from the configuration, the lock state, and the
sentinel, without performing an effect.

The alternative was computing the plan while executing it, which lost because a
dry run could not print what a real run would do without doing it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-002` in `docs/spec/engine.md`, its first obligation.

## REQ-3003

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Execution MUST take a `Plan` and the effects.

Rendering the plan and never executing it during a dry run is how REQ-1411 and
REQ-2814 add up to a guarantee rather than a convention (from
docs/spec/engine.md, high). The alternative was letting execution recompute the
plan, which lost because it gives two code paths for one decision, and they
drift (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-003` in `docs/spec/engine.md`, its first obligation.

## REQ-3010

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Components MUST be discovered by evaluating `init.star`, then merging
`local.star` when it exists, with a component declared in both counting once.

The alternative was requiring components in one file, which lost because
`local.star` is how one machine differs and is gitignored (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity is
abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-010` in `docs/spec/engine.md`.

## REQ-3011

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component's dependencies MUST be expanded transitively, so declaring an
aggregate brings in what it needs.

The alternative was requiring every component to be declared, which lost because
an aggregate module would then need its whole tree copied into `init.star` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-011` in `docs/spec/engine.md`, its first obligation.

## REQ-3012

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component whose platform or distribution guard does not match the current
machine MUST be dropped from the graph.

The alternative was running every component and letting hooks guard, which lost
because every component would need platform checks in every hook (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-012` in `docs/spec/engine.md`.

## REQ-3013

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Execution order MUST be a topological sort of the dependency graph, with
declaration order as the tie-break between components that have no dependency
between them.

`TopoSort` in `internal/lifecycle/toposort.go` takes the declaration-order map
for exactly this (from docs/spec/engine.md, high). The alternative was sorting
alphabetically, which lost because declaration order is what a user controls,
while alphabetical order is arbitrary and changes on rename (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-013` in `docs/spec/engine.md`.

## REQ-3014

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component's `after` list MUST be read from both the `component()` declaration
and the component file's own top-level `after` global.

A component declaring `after = ["@stdlib//components/apt"]` is relying on apt
being installed, and requiring it to be named twice would make every component
file a change to `init.star` as well (from docs/spec/engine.md, high).
`expandWithFileDeps` in `v0.1.0` does this, and an earlier draft that said
`after` orders without depending and ignores an unknown name was wrong (from
docs/spec/engine.md, high). The alternative was reading `after` only from
`component()` and ignoring an unknown name, which lost because a component that
names a dependency is relying on it, and requiring it twice makes every
component file a change to `init.star` too (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Nothing reverses it, because
it is what `v0.1.0` does (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-ENGINE-014` in `docs/spec/engine.md`, its first obligation.

## REQ-3015

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cycle MUST be reported with the components on it.

`TopoSort` reports only that there is a cycle, which leaves a user with a
hundred components and no way to find the two that point at each other (from
docs/spec/engine.md, high). The alternative was breaking the cycle arbitrarily,
which lost because that gives a silently chosen order that changes between runs
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-015` in `docs/spec/engine.md`, its first obligation.

## REQ-3016

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A filter naming components MUST restrict the run to those components and their
dependencies.

This changes behaviour on purpose: `filterDecls` in `v0.1.0` returns an error
already, and the requirement states it as an obligation rather than an
implementation detail (from docs/spec/engine.md, high). The alternative was
running nothing when the filter matches nothing, which lost because
`meowctl apply nvim` for a component called `neovim` would report success and do
nothing (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if
scripts need the permissive behaviour often enough to complain (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-016` in `docs/spec/engine.md`, its first obligation.

## REQ-3017

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component named by a bare name MUST be looked for as `components/<name>.star`
and then as `components/<name>/init.star`.

Both layouts are in use: `meowctl-stdlib` lays every component out as a
directory with an `init.star`, and a hand-written configuration usually has one
file per component (from docs/spec/engine.md, high). `cf1774d` added the
directory rule so a component's `render_file` finds the data files beside its
hook (from docs/spec/engine.md, high). The alternative was accepting one layout,
which lost because both are in use: the standard library is directories, and a
hand-written configuration is files (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-017` in `docs/spec/engine.md`, its first obligation.

## REQ-3018

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A bare name in the `after` list of a module's component MUST resolve inside that
module, as `<module>//components/<name>`.

A module's components refer to each other by name: `@dotmeow`'s root component
says `after = ["fish-config"]`, meaning the one beside it (from
docs/spec/engine.md, high). Resolving that name against the configuration looks
for a file the user never wrote, and fails on every configuration that uses an
aggregate module (from docs/spec/engine.md, high). The alternative was requiring
a module's components to name each other in full, which lost because every
component would carry its own module's name, which it cannot know when the
module is replaced or renamed (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-018` in `docs/spec/engine.md`.

## REQ-3020

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every component MUST be evaluated once to collect its globals and register
package-manager handlers, before any hook runs. See REQ-2603.

The alternative was registering handlers as components are reached, which lost
because ordering would then decide whether a `pkg()` resolves (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-020` in `docs/spec/engine.md`.

## REQ-3021

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The second pass MUST call hooks in graph order, reusing the globals from the
first rather than re-evaluating.

The alternative was re-evaluating per phase, which lost because that means
thirteen evaluations of every component, and a component with side effects at
module scope would repeat them (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a component legitimately needs per-phase evaluation (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-021` in `docs/spec/engine.md`.

## REQ-3030

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A phase MUST run its hook for every component in order.

An earlier draft collected every failure and reported them together, and
`fix(lifecycle): fail-fast on component failure and trigger rollback` changed
that, because a component failing early makes every component that depended on
it fail too -- fifty tools reporting "mise: executable file not found" when mise
is what failed (from docs/spec/engine.md, high). `PhaseError` still carries a
list because one failure is a list of one (from docs/spec/engine.md, high). The
alternative was collecting every failure and reporting them together, which lost
because one component failing makes everything after it fail too, and fifty
errors about a tool that never installed bury the one that matters (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a phase appears
whose components are genuinely independent (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-030` in `docs/spec/engine.md`, its first obligation.

## REQ-3031

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A phase set MUST run its phases in the order REQ-1011 gives.

The alternative was continuing past a failed phase, which lost because `install`
would fail and then `install_configure` would run against a half-installed
system (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-031` in `docs/spec/engine.md`, its first obligation.

## REQ-3032

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failed phase set MUST trigger rollback unless the caller disabled it.

The alternative was leaving the system as it is, which lost because the journal
exists so a failed run does not leave a half-configured machine (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-032` in `docs/spec/engine.md`, its first obligation.

## REQ-3033

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component whose hook is absent MUST be recorded as completed, not skipped.

Absence means the component has nothing to do in this phase, which is a success;
see REQ-2231 (from docs/spec/engine.md, high). The alternative was recording it
as a skip, which lost because a component with nothing to do in a phase has
succeeded at it, and calling it a skip makes every plan noisy (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-033` in `docs/spec/engine.md`, its first obligation.

## REQ-3034

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

During a dry run the engine MUST give each phase an executor built for that
phase, because whether a command runs depends on whether the phase is read-only;
see REQ-1611.

Choosing an implementation per phase differs from a method branching on a flag:
no code below `meowctl-cli` asks whether this is a dry run while it is doing
something, and REQ-2814 still holds (from docs/spec/engine.md, high). The engine
is the only place that knows both the flag and the phase, because the command
line knows the flag and not the phases, and the executor knows the phase it was
built for and not the flag (from docs/spec/engine.md, high). The alternative was
building one executor for the whole run, which lost because whether a command
runs depends on the phase, and the command line does not know the phases (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if the read-only
distinction disappears (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-034` in `docs/spec/engine.md`.

## REQ-3035

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A runtime hook phase MUST run over every component in graph order without a
`Plan`.

The runtime hook phases belong to no phase set, which is why there is nothing to
plan: `shell` runs on every shell spawn, so skipping a component because it ran
last time would mean a shell without its integration (from docs/spec/engine.md,
high). Recording thousands of completions would grow `state.toml` without bound,
and a rollback on a shell spawn would undo the previous one; see REQ-1013 and
REQ-3465 (from docs/spec/engine.md, high). The alternative was planning a
runtime hook like any other phase, which lost because a component skipped
because it ran last time means a shell without its integration, on every spawn
after the first (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-035` in `docs/spec/engine.md`, its first obligation.

## REQ-3040

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component already recorded as completed for a phase MUST be skipped, unless
the caller forced a re-run.

The alternative was re-running everything, which lost because `apply` on a
configured machine would redo every install (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-040` in `docs/spec/engine.md`.

## REQ-3041

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component MUST be recorded as completed immediately after its hook succeeds,
not at the end of the phase, so an interrupted run resumes where it stopped.

Because each completion is written as it happens, the sentinel needs no flush
when a run is interrupted (from docs/spec/engine.md, high). The alternative was
recording at the end of the phase, which lost because an interrupted run would
redo everything it had already done (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-041` in `docs/spec/engine.md`.

## REQ-3042

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A non-empty rollback journal at startup MUST be reported as an interrupted
previous run before anything else happens; see REQ-2025.

The alternative was replaying the journal silently, or ignoring it, which lost
because either surprises the user: one changes their system without asking, and
the other loses the undo (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-042` in `docs/spec/engine.md`.

## REQ-3043

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component whose module fingerprint differs from what `installed.lock` recorded
MUST have its completion records cleared, so the next run re-links it.

`computeStaleComponents` in `internal/cli/apply.go` is the computation in
`v0.1.0`, and `fix: correct module updates` is why it exists (from
docs/spec/engine.md, high). The alternative was comparing recorded names only,
which lost because a module bump would not re-link, which is the bug
`fix: correct module updates` closed (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-043` in `docs/spec/engine.md`, its first obligation.

## REQ-3044

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Staleness MUST be computed from the fingerprint in REQ-1233, so a GitHub module
re-synced to a new commit invalidates even though no version changed.

The alternative was using the version, which lost because a GitHub module
re-synced to a new commit keeps its version (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-044` in `docs/spec/engine.md`.

## REQ-3050

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The engine MUST emit `PlanComputed` before execution, `PhaseStarted` and
`PhaseFinished` around each phase, and `ComponentStarted`, `ComponentSkipped` or
`ComponentFinished` around each component.

The alternative was emitting at a coarser grain, which lost because a sink could
not show progress per component (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-050` in `docs/spec/engine.md`.

## REQ-3051

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The engine MUST NOT hold a renderer.

This is defect #11 (from docs/spec/engine.md, high). `Runner` in
`internal/lifecycle/runner.go` has a `Writer tui.Writer` field and falls back to
constructing one (from docs/spec/engine.md, high). The alternative was holding a
writer, as `Runner` does, which lost because that is defect #11, and
`SuspendOutput` is its cost (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-051` in `docs/spec/engine.md`, its first obligation.

## REQ-3052

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every skip MUST carry its reason: already completed, filtered out, or platform
mismatch.

An absent hook is not a skip; see REQ-3033 (from docs/spec/engine.md, high). A
skip a user cannot explain is what made `v0.1.0`'s dry run misleading (from
docs/spec/engine.md, high). `v0.1.0` carries no reason on a skip, and the plan
needs one in order to be worth printing (from docs/spec/engine.md, high). The
alternative was reporting a bare count, which lost because "120 components
skipped" is not actionable (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-052` in `docs/spec/engine.md`.

## REQ-3060

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hook failing MUST name the component, the phase, and the underlying error.

The alternative was reporting the underlying error alone, which lost because the
user cannot tell which component or phase produced it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-060` in `docs/spec/engine.md`.

## REQ-3061

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A rollback that partially succeeds MUST report which inverses failed.

The alternative was reporting success or failure, which lost because `partial`
is the case that needs manual attention (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-061` in `docs/spec/engine.md`, its first obligation.

## REQ-3062

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run interrupted by a signal MUST stop before starting the next component.

The engine learns of the interrupt through a flag the caller owns and the runner
reads, and nothing below `meowctl-cli` installs a signal handler (from
docs/spec/engine.md, high). The flag interrupts the gap between components and
not a component, because a hook halfway through `brew install` is not something
the engine can stop, and a terminal's interrupt reaches the whole process group
anyway (from docs/spec/engine.md, high). The alternative was stopping
immediately, mid-component, which lost because a component interrupted mid-hook
leaves a state the journal describes but the sentinel does not (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-062` in `docs/spec/engine.md`, its first obligation.

## REQ-3063

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component that fails MUST NOT prevent the phase from reporting the components
that already succeeded.

The alternative was reporting the failure alone, which lost because a user
cannot tell what already applied (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-063` in `docs/spec/engine.md`.

## REQ-3064

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An interrupted run MUST NOT roll back.

The journal is what the next run finds and reports, and undoing work the user
stopped is not what stopping asked for; see REQ-2025 (from docs/spec/engine.md,
high). The alternative was rolling back what the interrupted run had done, which
lost because undoing work the user stopped is not what stopping asked for, and
the journal already tells the next run what is there (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-064` in `docs/spec/engine.md`.

## REQ-3100

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Plan` MUST name the phases to run, the components in each, and which are
skipped and why.

The alternative was computing the plan while executing it, which lost because a
dry run could not print what a real run would do without doing it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-002` in `docs/spec/engine.md`, its second obligation.

## REQ-3101

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run MUST render the plan.

Rendering the plan and never executing it during a dry run is how REQ-1411 and
REQ-2814 add up to a guarantee rather than a convention (from
docs/spec/engine.md, high). The alternative was letting execution recompute the
plan, which lost because it gives two code paths for one decision, and they
drift (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-003` in `docs/spec/engine.md`, its second obligation.

## REQ-3102

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run MUST NOT execute the plan.

Rendering the plan and never executing it during a dry run is how REQ-1411 and
REQ-2814 add up to a guarantee rather than a convention (from
docs/spec/engine.md, high). The alternative was letting execution recompute the
plan, which lost because it gives two code paths for one decision, and they
drift (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-003` in `docs/spec/engine.md`, its third obligation.

## REQ-3103

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component reached through transitive expansion and not declared by the
configuration MUST be marked as such, because a `meowctl remove` of one tool
must not run the uninstall hook of the package manager it was reached through;
see REQ-3032.

The alternative was requiring every component to be declared, which lost because
an aggregate module would then need its whole tree copied into `init.star` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-011` in `docs/spec/engine.md`, its second obligation.

## REQ-3104

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A name in a component's `after` list that the configuration does not declare
MUST be pulled into the graph.

A component declaring `after = ["@stdlib//components/apt"]` is relying on apt
being installed, and requiring it to be named twice would make every component
file a change to `init.star` as well (from docs/spec/engine.md, high).
`expandWithFileDeps` in `v0.1.0` does this, and an earlier draft that said
`after` orders without depending and ignores an unknown name was wrong (from
docs/spec/engine.md, high). The alternative was reading `after` only from
`component()` and ignoring an unknown name, which lost because a component that
names a dependency is relying on it, and requiring it twice makes every
component file a change to `init.star` too (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Nothing reverses it, because
it is what `v0.1.0` does (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-ENGINE-014` in `docs/spec/engine.md`, its second obligation.

## REQ-3105

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A cycle MUST exit with the configuration code.

`TopoSort` reports only that there is a cycle, which leaves a user with a
hundred components and no way to find the two that point at each other (from
docs/spec/engine.md, high). The alternative was breaking the cycle arbitrarily,
which lost because that gives a silently chosen order that changes between runs
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-015` in `docs/spec/engine.md`, its second obligation.

## REQ-3106

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A name in a filter that matches nothing MUST be an error rather than an empty
run.

This changes behaviour on purpose: `filterDecls` in `v0.1.0` returns an error
already, and the requirement states it as an obligation rather than an
implementation detail (from docs/spec/engine.md, high). The alternative was
running nothing when the filter matches nothing, which lost because
`meowctl apply nvim` for a component called `neovim` would report success and do
nothing (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if
scripts need the permissive behaviour often enough to complain (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-016` in `docs/spec/engine.md`, its second obligation.

## REQ-3107

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `component_dir` of a component named by a bare name MUST be
`components/<name>/` when that directory exists and `components/` otherwise.

Both layouts are in use: `meowctl-stdlib` lays every component out as a
directory with an `init.star`, and a hand-written configuration usually has one
file per component (from docs/spec/engine.md, high). `cf1774d` added the
directory rule so a component's `render_file` finds the data files beside its
hook (from docs/spec/engine.md, high). The alternative was accepting one layout,
which lost because both are in use: the standard library is directories, and a
hand-written configuration is files (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-017` in `docs/spec/engine.md`, its second obligation.

## REQ-3108

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A phase MUST stop at the first component that fails.

An earlier draft collected every failure and reported them together, and
`fix(lifecycle): fail-fast on component failure and trigger rollback` changed
that, because a component failing early makes every component that depended on
it fail too -- fifty tools reporting "mise: executable file not found" when mise
is what failed (from docs/spec/engine.md, high). `PhaseError` still carries a
list because one failure is a list of one (from docs/spec/engine.md, high). The
alternative was collecting every failure and reporting them together, which lost
because one component failing makes everything after it fail too, and fifty
errors about a tool that never installed bury the one that matters (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a phase appears
whose components are genuinely independent (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-030` in `docs/spec/engine.md`, its second obligation.

## REQ-3109

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A phase set MUST stop at the first failed phase.

The alternative was continuing past a failed phase, which lost because `install`
would fail and then `install_configure` would run against a half-installed
system (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-031` in `docs/spec/engine.md`, its second obligation.

## REQ-3110

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The rollback outcome of a failed phase set MUST be recorded; see REQ-2024.

The alternative was leaving the system as it is, which lost because the journal
exists so a failed run does not leave a half-configured machine (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-032` in `docs/spec/engine.md`, its second obligation.

## REQ-3111

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component whose hook is absent MUST also be reported as finishing with nothing
to do rather than as succeeding, so a reader can tell a component that did work
from one that had none.

Absence means the component has nothing to do in this phase, which is a success;
see REQ-2231 (from docs/spec/engine.md, high). The alternative was recording it
as a skip, which lost because a component with nothing to do in a phase has
succeeded at it, and calling it a skip makes every plan noisy (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-033` in `docs/spec/engine.md`, its second obligation.

## REQ-3112

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A runtime hook phase MUST NOT consult the sentinel.

The runtime hook phases belong to no phase set, which is why there is nothing to
plan: `shell` runs on every shell spawn, so skipping a component because it ran
last time would mean a shell without its integration (from docs/spec/engine.md,
high). Recording thousands of completions would grow `state.toml` without bound,
and a rollback on a shell spawn would undo the previous one; see REQ-1013 and
REQ-3465 (from docs/spec/engine.md, high). The alternative was planning a
runtime hook like any other phase, which lost because a component skipped
because it ran last time means a shell without its integration, on every spawn
after the first (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-035` in `docs/spec/engine.md`, its second obligation.

## REQ-3113

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A runtime hook phase MUST NOT record what finished.

The runtime hook phases belong to no phase set, which is why there is nothing to
plan: `shell` runs on every shell spawn, so skipping a component because it ran
last time would mean a shell without its integration (from docs/spec/engine.md,
high). Recording thousands of completions would grow `state.toml` without bound,
and a rollback on a shell spawn would undo the previous one; see REQ-1013 and
REQ-3465 (from docs/spec/engine.md, high). The alternative was planning a
runtime hook like any other phase, which lost because a component skipped
because it ran last time means a shell without its integration, on every spawn
after the first (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-035` in `docs/spec/engine.md`, its third obligation.

## REQ-3114

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A runtime hook phase MUST NOT journal.

The runtime hook phases belong to no phase set, which is why there is nothing to
plan: `shell` runs on every shell spawn, so skipping a component because it ran
last time would mean a shell without its integration (from docs/spec/engine.md,
high). Recording thousands of completions would grow `state.toml` without bound,
and a rollback on a shell spawn would undo the previous one; see REQ-1013 and
REQ-3465 (from docs/spec/engine.md, high). The alternative was planning a
runtime hook like any other phase, which lost because a component skipped
because it ran last time means a shell without its integration, on every spawn
after the first (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-035` in `docs/spec/engine.md`, its fourth obligation.

## REQ-3115

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A runtime hook phase MUST NOT roll back.

The runtime hook phases belong to no phase set, which is why there is nothing to
plan: `shell` runs on every shell spawn, so skipping a component because it ran
last time would mean a shell without its integration (from docs/spec/engine.md,
high). Recording thousands of completions would grow `state.toml` without bound,
and a rollback on a shell spawn would undo the previous one; see REQ-1013 and
REQ-3465 (from docs/spec/engine.md, high). The alternative was planning a
runtime hook like any other phase, which lost because a component skipped
because it ran last time means a shell without its integration, on every spawn
after the first (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-035` in `docs/spec/engine.md`, its fifth obligation.

## REQ-3116

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every component belonging to a module whose fingerprint changed MUST be cleared,
including transitive ones `installed.lock` does not name directly.

`computeStaleComponents` in `internal/cli/apply.go` is the computation in
`v0.1.0`, and `fix: correct module updates` is why it exists (from
docs/spec/engine.md, high). The alternative was comparing recorded names only,
which lost because a module bump would not re-link, which is the bug
`fix: correct module updates` closed (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-043` in `docs/spec/engine.md`, its second obligation.

## REQ-3117

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The engine MUST NOT take a renderer as a field.

This is defect #11 (from docs/spec/engine.md, high). `Runner` in
`internal/lifecycle/runner.go` has a `Writer tui.Writer` field and falls back to
constructing one (from docs/spec/engine.md, high). The alternative was holding a
writer, as `Runner` does, which lost because that is defect #11, and
`SuspendOutput` is its cost (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-051` in `docs/spec/engine.md`, its second obligation.

## REQ-3118

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The engine MUST NOT format output.

This is defect #11 (from docs/spec/engine.md, high). `Runner` in
`internal/lifecycle/runner.go` has a `Writer tui.Writer` field and falls back to
constructing one (from docs/spec/engine.md, high). The alternative was holding a
writer, as `Runner` does, which lost because that is defect #11, and
`SuspendOutput` is its cost (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-051` in `docs/spec/engine.md`, its third obligation.

## REQ-3119

- class: functional
- status: withdrawn
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Replaced by REQ-3051 and REQ-3117.

Neither a writer field nor a fallback that constructs a writer MUST exist in the
engine.

Withdrawn during onboarding: the source's "neither MUST exist here" restates the
first two obligations of `R-ENGINE-051` against `v0.1.0`'s `Runner`. A writer
field is what [REQ-3117] forbids, and a fallback that constructs a writer is a
way of holding one, which [REQ-3051] forbids, so no test or check could hold
this apart from those two (from docs/spec/engine.md:199-202, high).

This is defect #11 (from docs/spec/engine.md, high). `Runner` in
`internal/lifecycle/runner.go` has a `Writer tui.Writer` field and falls back to
constructing one (from docs/spec/engine.md, high). The alternative was holding a
writer, as `Runner` does, which lost because that is defect #11, and
`SuspendOutput` is its cost (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-051` in `docs/spec/engine.md`, its fourth obligation.

## REQ-3120

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A rollback that partially succeeds MUST record the `partial` outcome.

The alternative was reporting success or failure, which lost because `partial`
is the case that needs manual attention (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-061` in `docs/spec/engine.md`, its second obligation.

## REQ-3121

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A run interrupted by a signal MUST leave the journal intact for the next run to
find; see REQ-3042.

The engine learns of the interrupt through a flag the caller owns and the runner
reads, and nothing below `meowctl-cli` installs a signal handler (from
docs/spec/engine.md, high). The flag interrupts the gap between components and
not a component, because a hook halfway through `brew install` is not something
the engine can stop, and a terminal's interrupt reaches the whole process group
anyway (from docs/spec/engine.md, high). The alternative was stopping
immediately, mid-component, which lost because a component interrupted mid-hook
leaves a state the journal describes but the sentinel does not (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-ENGINE-062` in `docs/spec/engine.md`, its second obligation.

## REQ-3140

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `local.star` that exists and can't be read or evaluated MUST stop the command
before any phase runs.

A machine overlay that is skipped or half evaluated would apply the shared
configuration without the local one, so a file that can't be read is a failure,
not an absence.

Added during onboarding from the failure-path research; the shipped binary stops
on an evaluation error with the configuration code, and skips a file it can't
read as if it were absent (from crates/meowctl-cli/src/run/commands.rs:259-289
and commands.rs:264-266, high).

## REQ-3141

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failure during discovery MUST stop the command before any phase runs.

The graph and the package-manager registry need every component, so a run
without one of them would order or dispatch wrongly.

Added during onboarding from the failure-path research; the shipped `discover`
stops at the first error, and nothing runs (from
crates/meowctl-engine/src/discovery.rs:205-265, high).

## REQ-3142

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run MUST exit non-zero when a hook fails against the dry-run effects.

A dry run that shows success for a hook that will fail is the silent false
success ADR-0023 calls worse than no dry run.

A dry run runs hooks against the dry-run effects, as REQ-3172 requires, so a
hook that fails there fails the dry run.

Added during onboarding from the failure-path research; the shipped
`apply --dry-run` renders the plan and runs no hook (from
crates/meowctl-cli/src/run/commands.rs:447-455, high).

## REQ-3172

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A dry run of a phase set MUST run each planned hook against the dry-run effects
after it renders the plan.

Four decisions already assume it: ADR-0022 has dry-run reads see the writes the
run recorded, ADR-0023 has a dry run predict failure, ADR-0024 chooses the
dry-run executor per phase, and REQ-1611 runs read-only commands so an
`install_check` hook can ask what is installed (from
project/adrs/ADR-0022-dry-run-reads-see-writes.md,
project/adrs/ADR-0023-dry-run-predicts-failure.md and
project/requirements/REQ-1611-dry-run-runs-read-only-commands.md, high). The
changelog stated the same intent before onboarding corrected it to the shipped
behaviour: "A dry run is a `FileSystem` and an `Executor` that cannot write, so
it predicts exactly what a real run would do" (from `CHANGELOG.md` as #97 left
it, high). REQ-3422 only requires the plan to be rendered, so the two hold
together (from project/requirements/REQ-3422-dry-run-renders-plan.md, high).

`v0.1.0` split the commands: `apply`, `add`, `remove` and `update` printed the
plan and stopped, while `upgrade` and `verify` ran every hook with a dry-run
`ctx` (from `git show v0.1.0:internal/cli/apply.go` lines 492-493 and
`v0.1.0:internal/cli/lifecycle.go` lines 849-940, high). Running hooks in every
dry run keeps `upgrade` and `verify` at parity and changes only the terminal
output of `apply`, which the parity principle exempts (from CLAUDE.md, high).

Added during onboarding to answer whether a dry run runs hooks; the shipped
binary runs none (BUG-0020).

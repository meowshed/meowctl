---
artifact: requirements
topic: pm
revised: 2026-12-05
---

# Pm

## REQ-2601

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component MUST be registered as a handler when it exports all four of
`pm_name`, `install_pkg`, `uninstall_pkg`, and `interrogate`.

The alternative was to register on `pm_name` alone, which lost because a
component with a name and no `install_pkg` accepts declarations and fails at
dispatch (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-001` in `docs/spec/pm.md`, its first obligation.

## REQ-2602

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`update_pkg` and `add_repo` MUST be optional.

The alternative was to require all six exports, which lost because most handlers
never needed an update path (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-002` in `docs/spec/pm.md`.

## REQ-2603

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Registration MUST happen during the first evaluation pass, before any hook runs,
so that a hook in the first component can declare a package handled by the last.

See REQ-3020 (from docs/spec/pm.md, high). The alternative was to register
lazily on first use, which lost because a hook in the first component could not
declare a package handled by the last (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-003` in `docs/spec/pm.md`.

## REQ-2604

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Two components exporting the same `pm_name` MUST be reported rather than
silently resolved.

`v0.1.0` overwrites the earlier handler, which makes which one wins depend on
evaluation order (from docs/spec/pm.md, high). The alternative was to overwrite,
as `v0.1.0` does, which lost because which handler wins then depends on graph
order (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a
configuration is found that legitimately shadows a handler (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-004` in `docs/spec/pm.md`.

## REQ-2610

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `pkg()` declaration MUST dispatch to
`install_pkg(ctx, name, version, **kwargs)` on the handler for its manager.

The alternative was to install directly from the declaration, which lost because
every manager would then be code in the binary (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-010` in `docs/spec/pm.md`.

## REQ-2611

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `unpkg()` declaration MUST dispatch to `uninstall_pkg`, and a `uppkg()`
declaration to `update_pkg`.

The alternative was to route removal through `install_pkg`, which lost because
the operations differ per manager (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-011` in `docs/spec/pm.md`.

## REQ-2612

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When a handler exports no `update_pkg`, `uppkg()` MUST fall back to
`install_pkg(ctx, name, "latest", **kwargs)`.

`DispatchUpdate` in `internal/pkg/registry.go` is the fallback, and removing it
would break every handler that never defined an update path (from
docs/spec/pm.md, high). The alternative was to fail when `update_pkg` is absent,
which lost for that reason (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-012` in `docs/spec/pm.md`.

## REQ-2613

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `repo()` declaration MUST dispatch to `add_repo(ctx, **kwargs)`.

The alternative was to ignore `repo()` for a handler without `add_repo`, which
lost because a repository is silently not added, and then packages cannot be
found (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-013` in `docs/spec/pm.md`, its first obligation.

## REQ-2614

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Dispatch MUST pass the calling component's `ctx`, so the handler's effects are
journaled against the component that asked for the package rather than against
the handler.

The alternative was to pass the handler's own `ctx`, which lost because effects
would be journaled against the handler, so rollback would attribute them wrongly
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table
names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-014` in `docs/spec/pm.md`.

## REQ-2615

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Declarations MUST be dispatched in declaration order within a component.

The alternative was to batch by manager, which lost because a package that
depends on a repository added by an earlier declaration would run first (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if batching is
measured to matter and ordering is preserved within it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-015` in `docs/spec/pm.md`, its first obligation.

## REQ-2620

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`query_pm(manager)` MUST call the handler's `interrogate(ctx)` and return its
result to the caller.

It runs during evaluation, on its own evaluation context, which is what
`builtinQueryPM` does with a separate thread (from docs/spec/pm.md, high). The
alternative was to evaluate `interrogate` in the caller's evaluation, which lost
because it would see the caller's accumulator (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-020` in `docs/spec/pm.md`.

## REQ-2621

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`interrogate` MUST be callable during a dry run, because it reads rather than
writes; see REQ-1611.

The alternative was to skip interrogation in a dry run, which lost because every
check hook would report nothing (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-021` in `docs/spec/pm.md`.

## REQ-2630

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `pkg()` naming a manager with no registered handler MUST fail naming the
manager and listing the managers that are registered.

A typo in a manager name is the common cause and the list is what makes it
obvious (from docs/spec/pm.md, high). The alternative was to fail with the
manager name only, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-030` in `docs/spec/pm.md`.

## REQ-2631

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A handler function that raises MUST fail the component that declared the
package, not the handler component.

The alternative was to fail the handler component, which lost because the user
would look at the standard library in place of their own declaration (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-031` in `docs/spec/pm.md`, its first obligation.

## REQ-2632

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A handler returning a value of an unexpected type MUST be reported as a handler
defect naming the function, rather than being coerced.

The alternative was to coerce the value, which lost because a handler bug
becomes a confusing downstream failure (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-032` in `docs/spec/pm.md`.

## REQ-2700

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A component exporting some but not all of them MUST NOT be registered.

The alternative was to register on `pm_name` alone, which lost because a
component with a name and no `install_pkg` accepts declarations and fails at
dispatch (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-001` in `docs/spec/pm.md`, its second obligation.

## REQ-2701

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The omission MUST be warned about when a component exports some but not all of
the four, because it is nearly always a mistake.

The alternative was to register on `pm_name` alone, which lost because a
component with a name and no `install_pkg` accepts declarations and fails at
dispatch (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-001` in `docs/spec/pm.md`, its third obligation.

## REQ-2702

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `repo()` declaration MUST fail naming the manager when the handler exports no
`add_repo`.

The alternative was to ignore `repo()` for a handler without `add_repo`, which
lost because a repository is silently not added, and then packages cannot be
found (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-013` in `docs/spec/pm.md`, its second obligation.

## REQ-2703

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Components MUST be processed in the graph order when package declarations are
dispatched; see REQ-3013.

The alternative was to batch by manager, which lost because a package that
depends on a repository added by an earlier declaration would run first (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if batching is
measured to matter and ordering is preserved within it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-PM-015` in `docs/spec/pm.md`, its second obligation.

## REQ-2704

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The message for a handler function that raises MUST name both the declaring
component and the handler component.

The alternative was to fail the handler component, which lost because the user
would look at the standard library in place of their own declaration (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-PM-031` in `docs/spec/pm.md`, its second obligation.

## REQ-2706

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-2600
- verification: behavioural

A `pkg()`, `unpkg()` or `uppkg()` called while a hook runs MUST be dispatched
to its handler before the call returns.

A hook that installs a tool and then runs it depends on this, and the standard
library's `flatpak`, `luarocks` and `python` components do. `v0.1.0`'s
`builtinPkg` dispatches a hook-level call immediately and defers only a
declaration made at the top level of a file (BUG-0050).

## REQ-2708

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-2600
- verification: behavioural

A `repo()` called while a hook runs MUST be dispatched to its handler's
`add_repo` before the call returns.

A hook that adds a repository and then installs from it depends on this, and
the standard library's `mise` component does on Fedora and Debian. `v0.1.0`'s
`builtinRepo` dispatches a hook-level call immediately, as `builtinPkg` does
(BUG-0080).

## REQ-2710

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-2600
- verification: behavioural

A `pkg()` declaration MUST NOT be dispatched in the `install_configure` phase.

The `install` phase installs it, and `install_configure` runs after it to
configure what was installed, so a second dispatch installs the package twice.
`v0.1.0`'s `PMRegistry.Dispatch` calls `install_pkg` only for `install`
(BUG-0090).

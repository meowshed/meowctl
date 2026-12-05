---
artifact: requirements
topic: starlark
revised: 2026-12-05
---

# Starlark

## REQ-2201

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The predeclared set MUST be exactly what `makePredeclared` in
`internal/starlark/builtins.go` provides: `component`, `pkg`, `unpkg`, `uppkg`,
`repo`, `query_pm`, `dep`, `module`, `replace`, `select`, `platform`, and the
`json` module.

The Starlark surface is what users touch, and `v0.2.0` changes the
implementation underneath it from `go.starlark.net` to `starlark-rust` without
changing what a component file may say (from docs/spec/starlark.md, high). The
alternative was to add a builtin that would be useful, which lost because every
addition is surface that `v0.1.0` cannot evaluate, so a component using it stops
working on the old binary; revisit if the Go tree is deleted and 0.3.0 opens the
API (from docs/design/0.2.0-requirement-tradeoffs.md, high). The Go tree was
deleted at the cutover, which meets the first half of that condition without
reversing the requirement on its own (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-001` in `docs/spec/starlark.md`, its first obligation.

## REQ-2202

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`component(name, after = [], **kwargs)` MUST record a declaration carrying the
name, the ordering hints, and any extra keyword arguments, in declaration order.
`name` may be positional or named and is required; `after` is named only and
must be a list of strings.

The alternative was to take `after` as a dependency, which lost because `after`
orders without pulling in, and conflating the two changes which components run;
revisit if parity is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md,
high). `name` is positional or named because `component(name = ...)` is how a
generated configuration writes it (from
crates/meowctl-starlark/tests/evaluation.rs:372-373, high).

Migrated from `R-STAR-002` in `docs/spec/starlark.md`.

## REQ-2203

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`pkg(manager, name, version = "", **kwargs)` MUST record a package declaration.

The positional order is `manager` before `name`, so `pkg("brew", "git")`
installs git with Homebrew (from docs/spec/starlark.md, high). The order reads
backwards, and it is what `parsePkgArgs` in `internal/starlark/builtins.go`
accepts; most components write both arguments by keyword, which is why the order
rarely shows (from docs/spec/starlark.md, high). The alternative was a separate
builtin per manager, which lost because handlers are components and not code, so
the manager is an argument, and the table names no condition that would reverse
it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-003` in `docs/spec/starlark.md`, its first obligation.

## REQ-2204

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`repo(...)` MUST record a repository declaration targeting a named manager.

The alternative was to fold `repo` into `pkg`, which lost because a repository
is added once per manager and not once per package, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). A repository declaration is
how a component adds a tap or a PPA before its packages resolve (from
crates/meowctl-starlark/tests/evaluation.rs:532-533, high).

Migrated from `R-STAR-004` in `docs/spec/starlark.md`.

## REQ-2205

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`query_pm(manager)` MUST call the registered handler's `interrogate` on its own
evaluation and return what it returns.

It is the one builtin that runs user code during evaluation; see REQ-2620 (from
docs/spec/starlark.md, high). The alternative was to return a cached
interrogation, which lost because a hook asks because it wants the current
state; revisit if interrogation becomes slow enough to need caching within one
run (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-005` in `docs/spec/starlark.md`.

## REQ-2206

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`dep`, `module`, and `replace` MUST read every manifest meowctl encounters: a
`deps.mod`, which meowctl writes, and a `MODULE.meow`, which a module author
writes.

One grammar serves both files; see REQ-1211 (from docs/spec/starlark.md, high).
`v0.1.0` has three readers: the evaluator's builtins read `init.star`,
`internal/modfile` has its own `module`, `dep` and `replace` for `deps.mod`, and
`parseModuleMeow*` inside the loader has a third pair for `MODULE.meow`, whose
`module()` ignores its arguments entirely (from docs/spec/starlark.md, high).
The alternative was a separate `deps.mod` parser, which lost because of the
reasons the trade-off row for REQ-1210 gives, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-006` in `docs/spec/starlark.md`, its first obligation.

## REQ-2207

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`platform()` MUST return a struct carrying the operating system, the
architecture, and, on Linux, the distribution and its `ID_LIKE` value.

`makePlatformStruct` in `v0.1.0` is the shape (from docs/spec/starlark.md,
high). The alternative was to return a dict, which lost because a struct is what
components index today; revisit if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-007` in `docs/spec/starlark.md`.

## REQ-2208

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`select(cases)` MUST choose by platform using the matching rules in
`matchesPlatform` and `matchesLinuxDistro`, including matching a distribution
through `ID_LIKE` so a Mint machine matches a `debian` case.

The alternative was exact distribution matching only, which lost because a Mint
machine would miss every `debian` case, and `ID_LIKE` exists for this, and the
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-008` in `docs/spec/starlark.md`.

## REQ-2210

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Declarations MUST be collected per evaluation, not in a global.

`v0.1.0` reaches the accumulator through thread-local state, and the equivalent
must be per-evaluation here, so a second evaluation does not see the first one's
declarations (from docs/spec/starlark.md, high). The alternative was a global
accumulator, which lost because two evaluations in one process would see each
other's declarations, and the table names no condition that would reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-010` in `docs/spec/starlark.md`.

## REQ-2211

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

The accumulator MUST hold owned data.

No Starlark value may outlive the evaluation that produced it, which is a
constraint `go.starlark.net` did not impose and `starlark-rust` does (from
docs/spec/starlark.md, high). M0 found that `Module::with_temp_heap` scopes a
module and its heap to a closure, so the compiler enforces this requirement and
the evaluation boundary is where declarations become owned data (from
docs/spec/starlark.md, high). The alternative was to hold Starlark values, which
lost because M0 showed the heap is closure-scoped and they cannot escape; the
table says nothing reverses it, since the compiler enforces it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-011` in `docs/spec/starlark.md`.

## REQ-2212

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Declaration order MUST be preserved.

It is the tie-break the component graph uses when two components have no
dependency between them; see REQ-3013 (from docs/spec/starlark.md, high). The
alternative was to sort declarations, which lost because order is the graph's
tie-break, and sorting changes execution order, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-012` in `docs/spec/starlark.md`.

## REQ-2220

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`load()` MUST resolve through a composite loader covering the four schemes
`internal/starlark/loader/composite.go` handles: a path relative to the config
directory, `self://`, `user://`, `github://owner/repo@ref//path`, and
`@name//path` for a registry module.

The alternative was one loader per scheme, chosen by the caller, which lost
because the caller would need to know the scheme before parsing the URL, and the
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-020` in `docs/spec/starlark.md`.

## REQ-2221

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A registry URL whose final segment contains no `.` MUST resolve to
`<path>/init.star` inside the module. A path whose final segment does contain a
`.` is taken as written.

So `@stdlib//components/apt` resolves to `components/apt/init.star`, which is
how every stdlib component is laid out, and `@stdlib//components/apt.star`
resolves to that file (from docs/spec/starlark.md, high). The doc comment on
`RegistryLoader` in `internal/starlark/loader/registry.go` says the two are
equivalent, but `parseRegistryURL`, which is what runs, appends `/init.star`
(from docs/spec/starlark.md, high). The alternative was to require the
extension, or to append `.star` in place of `/init.star`, which lost because
every stdlib component is a directory with an `init.star`, so either alternative
finds none of them; revisit if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-021` in `docs/spec/starlark.md`, its first obligation.

## REQ-2222

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module file MUST be integrity-checked before it is evaluated; see [REQ-2430].

Evaluating first and checking afterwards means the code already ran (from
docs/spec/starlark.md, high). The alternative was to verify after evaluating,
which lost because the code has already run, and the table names no condition
that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-022` in `docs/spec/starlark.md`.

## REQ-2223

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The same module URL loaded twice within one command MUST be evaluated once and
cached, matching `v0.1.0`, so a component graph that loads a shared helper from
twenty components pays for it once.

The alternative was to re-evaluate per load, which lost because a graph loading
one helper from twenty components pays twenty times; revisit if a module needs
per-load state (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-023` in `docs/spec/starlark.md`.

## REQ-2230

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The evaluator MUST call a named global function in an evaluated file, passing
the `ctx` value first and whatever else the caller supplies after it,
positionally and by keyword.

A lifecycle hook takes `ctx` alone, while a package-manager handler takes
`install_pkg(ctx, name, version, **kwargs)`, so the "its single argument" an
earlier draft said would make REQ-2610 unimplementable (from
docs/spec/starlark.md, high). The alternative was to pass arguments positionally
by convention, which lost because the one argument is named in every component
and changing it breaks all of them; revisit if parity is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-030` in `docs/spec/starlark.md`.

## REQ-2231

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hook that is absent MUST be a success, not an error.

Hooks are optional, and most components define two or three of the thirteen
(from docs/spec/starlark.md, high). The alternative was to require every hook,
which lost because most components define three of thirteen, and the table names
no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-031` in `docs/spec/starlark.md`.

## REQ-2232

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A global that is present but not callable MUST be an error naming the component
and the hook.

The alternative was to ignore a non-callable global, which lost because a typo
that shadows a hook name would silently skip the hook, and the table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-032` in `docs/spec/starlark.md`.

## REQ-2233

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An evaluation MUST report the value of every top-level name bound to a string.

`pm_name` is one, and it decides whether a component is a package-manager
handler and which manager it handles; see REQ-2601 (from docs/spec/starlark.md,
high). The evaluation reports a map in place of that one name, because the
evaluator has no business knowing which strings its callers care about (from
docs/spec/starlark.md, high). The alternative was to return `pm_name`
specifically, as `ScanGlobals` reads it, which lost because the evaluator would
then know which strings its callers care about, and the next caller would need
another method; revisit if nothing but `pm_name` is ever read this way (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-033` in `docs/spec/starlark.md`.

## REQ-2234

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An evaluation MUST likewise report the value of every top-level name bound to a
list of strings.

`platforms` and `distros` are two, and they decide whether a component runs on
this machine; see REQ-3012 (from docs/spec/starlark.md, high). The alternative
was to read the guards by re-parsing the file, which lost because the evaluation
already has the values, and a second reader is a second grammar; revisit if
guards stop being top-level globals (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-034` in `docs/spec/starlark.md`.

## REQ-2240

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An evaluation error MUST carry the file, the line, the column, and the source
text of the offending line, so `meowctl-cli` can render a diagnostic that points
at it; see [REQ-1032] and [REQ-3431].

M0 found that `Error::span()` returns a `FileSpan` of the form
`broken.star:2:1-12`, so the library satisfies this requirement without work in
`meowctl-starlark` (from docs/spec/starlark.md, high). The alternative was a
message with a file name, which is what `v0.1.0` gives, which lost because M0
showed the library gives spans for free, and the table names no condition that
would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-040` in `docs/spec/starlark.md`.

## REQ-2241

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error raised inside a `load()`ed module MUST carry the chain of files that
led to it, not only the innermost one.

The alternative was to report the innermost file, which lost because a failure
in a shared stdlib helper would not say which component loaded it, and the table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-041` in `docs/spec/starlark.md`.

## REQ-2242

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A Starlark `fail()` call MUST surface its message as a configuration error.

The alternative was to treat `fail()` as a general error, which lost because
`fail()` is how a component reports a configuration problem, and the table names
no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-042` in `docs/spec/starlark.md`, its first obligation.

## REQ-2250

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A file that does not parse MUST report the syntax error with its position.

A syntax error without a position sends the author searching the file for it
(inferred during onboarding, low), and `starlark-rust` reports a span and a
caret where `v0.1.0` names only the file (from ADR-0029, high).

Migrated from `R-STAR-050` in `docs/spec/starlark.md`, its first obligation.

## REQ-2251

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A builtin called with wrong or missing arguments MUST name the builtin, the
argument, and what was expected.

'Invalid arguments' sends the author reading the source of a binary they don't
have (from crates/meowctl-starlark/tests/evaluation.rs:586-588, high).
`starlark-rust`'s own message already names all three, and this requirement
keeps it so (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-051` in `docs/spec/starlark.md`.

## REQ-2252

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A configuration that loops forever MUST be stoppable from outside the
evaluation.

Neither binary bounds an evaluation: `go.starlark.net`'s step limit is off
unless `SetMaxExecutionSteps` is called, which `v0.1.0` never calls, and
`starlark-rust` 0.14 has no step limit (from docs/spec/starlark.md, high). The
only statement hook in `starlark-rust`, `before_stmt`, is `pub(crate)`, its
`#[doc(hidden)]` DAP alias is documented as not public API, and its callback
cannot fail an evaluation (from docs/spec/starlark.md, high). So the process is
what stops a runaway configuration: the first interrupt sets a flag the engine
reads between components, which an evaluation that never returns never reaches,
and the second interrupt kills the process, which is what REQ-3453 is for (from
docs/spec/starlark.md, high). The alternative was to claim a bound neither
binary has, which lost because `go.starlark.net`'s step limit is off unless set,
`v0.1.0` never sets it, and `starlark-rust` has no supported hook at all;
revisit if `starlark-rust` gains one (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

No test cites this yet; the evidence still missing is a test in
`tests/interrupt.rs` that sends two interrupts to an evaluation looping over
`range(1000000000000)` and asserts that the process ends by signal 2 within 10 s
(from crates/meowctl-cli/src/signals.rs:59-65, high).

Migrated from `R-STAR-052` in `docs/spec/starlark.md`, its first obligation.

## REQ-2253

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `load()` of a module that cannot be fetched MUST exit with the module code,
not the configuration code; see [REQ-1030].

M0 found that a load the loader refuses surfaces as an ordinary evaluation error
carrying the loader's message (from docs/spec/starlark.md, high). The
alternative was to report a fetch failure as a configuration error, which lost
because exit codes are how scripts tell a broken configuration from a broken
network, and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-053` in `docs/spec/starlark.md`.

## REQ-2300

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The predeclared set MUST NOT change: no name is added to it and none is removed
from it.

The Starlark surface is what users touch, and `v0.2.0` changes the
implementation underneath it from `go.starlark.net` to `starlark-rust` without
changing what a component file may say (from docs/spec/starlark.md, high). The
alternative was to add a builtin that would be useful, which lost because every
addition is surface that `v0.1.0` cannot evaluate, so a component using it stops
working on the old binary; revisit if the Go tree is deleted and 0.3.0 opens the
API (from docs/design/0.2.0-requirement-tradeoffs.md, high). The Go tree was
deleted at the cutover, which meets the first half of that condition without
reversing the requirement on its own (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-001` in `docs/spec/starlark.md`, its second obligation.

Onboarding reworded the source's "No ... MUST" to MUST NOT, because the record's
check refuses a negated subject; the meaning is unchanged.

## REQ-2301

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`unpkg` and `uppkg` MUST take the same shape as `pkg` for removal and update.

The alternative was a separate builtin per manager, which lost because handlers
are components and not code, so the manager is an argument, and the table names
no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-003` in `docs/spec/starlark.md`, its second obligation.

## REQ-2302

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Both `manager` and `name` are required, and either may be given positionally or
by keyword; supplying one both ways MUST be an error.

The positional order is `manager` before `name`, and most components write both
arguments by keyword (from docs/spec/starlark.md, high). The alternative was a
separate builtin per manager, which lost because handlers are components and not
code, so the manager is an argument, and the table names no condition that would
reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-003` in `docs/spec/starlark.md`, its third obligation.

## REQ-2303

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`module(name, version = "", compat = None)` MUST accept `compat` and record it.

The `v0.1.0` reader for `MODULE.meow` ignores the arguments of `module()`, which
is why every `MODULE.meow` in the meowshed organisation carries `compat` while
the other two readers would reject it (from docs/spec/starlark.md, high). The
builtin records `compat` without acting on it, because nothing reads it yet and
dropping it would leave a module declaring a newer schema indistinguishable from
one that declares none (from docs/spec/starlark.md, high). This is wider than
any single `v0.1.0` reader, so every manifest that parses today parses here
(from docs/spec/starlark.md, high). The alternative was a separate `deps.mod`
parser, which lost because of the reasons the trade-off row for REQ-1210 gives,
and the table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-006` in `docs/spec/starlark.md`, its second obligation.

## REQ-2304

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`@name` alone MUST resolve to the module's root `init.star`.

The alternative was to require the extension, or to append `.star` in place of
`/init.star`, which lost because every stdlib component is a directory with an
`init.star`, so either alternative finds none of them; revisit if parity is
abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-021` in `docs/spec/starlark.md`, its second obligation.

## REQ-2305

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A Starlark `fail()` call MUST exit with the configuration code.

The alternative was to treat `fail()` as a general error, which lost because
`fail()` is how a component reports a configuration problem, and the table names
no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-042` in `docs/spec/starlark.md`, its second obligation.

## REQ-2306

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A file that does not parse MUST NOT partially apply what came before it.

The alternative was to apply what parsed, which lost because half a
configuration applied is worse than none, and the table names no condition that
would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-050` in `docs/spec/starlark.md`, its second obligation.

## REQ-2307

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

meowctl MUST NOT claim to bound a configuration that loops forever from inside
the evaluation.

This replaces a requirement that claimed `v0.1.0` inherits the `go.starlark.net`
step limit, which is off unless `SetMaxExecutionSteps` is called and `v0.1.0`
never calls it (from docs/spec/starlark.md, high). A spec that promised a bound
would be promising something no reader could rely on (from
docs/spec/starlark.md, high). The alternative was to claim a bound neither
binary has, which lost because `go.starlark.net`'s step limit is off unless set,
`v0.1.0` never sets it, and `starlark-rust` has no supported hook at all;
revisit if `starlark-rust` gains one (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-STAR-052` in `docs/spec/starlark.md`, its second obligation.

Onboarding reworded the source's "No ... MUST" to MUST NOT, because the record's
check refuses a negated subject; the meaning is unchanged.

## REQ-2340

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `select` call whose cases match nothing and that carries no
`//conditions:default` MUST fail the evaluation.

A configuration meant to cover this machine that doesn't should say so at the
call, because returning `None` passes a silent gap into a hook.

Added during onboarding from the failure-path research; the shipped builtin
fails with `select: no condition matched and no //conditions:default provided`,
and no test covers it (from crates/meowctl-starlark/src/builtins.rs:275-303,
high).

## REQ-2341

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

On Linux, `platform()` MUST report the `ID`, `ID_LIKE` and `VERSION_ID` values
of `/etc/os-release`.

Every `distros` guard and every distribution case of `select` reads these
fields, and `v0.1.0` reads them from `/etc/os-release` in `linuxDistroInfo`.

Added during onboarding from the failure-path research; the shipped binary reads
no distribution, so the three fields are empty on every Linux machine (from
crates/meowctl-starlark/src/platform.rs:28-44 and
crates/meowctl-cli/src/run.rs:273, high).

## REQ-2342

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When `/etc/os-release` is absent or can't be read, `platform()` MUST return
empty distribution fields in place of failing.

An unknown distribution isn't a failure: a distribution-specific `select` case
falls through to its default, and a `distros` guard drops the component with its
reason [REQ-3012].

Added during onboarding from the failure-path research; the shipped binary
returns empty fields on every Linux machine, because it never reads the file
(from crates/meowctl-starlark/src/platform.rs:28-44, high).

## REQ-2343

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `query_pm` call outside a hook MUST fail with a configuration error saying
that `query_pm` works only inside a hook.

Interrogating a package manager during discovery would run user code before the
graph exists, so the call can't work there, and the message has to tell the
author where it does.

Added during onboarding from the failure-path research; the shipped message is
`query_pm("brew") needs a package-manager registry and this evaluation has
none`, which blames the evaluation (from
crates/meowctl-starlark/src/evaluator.rs:62-75, high).

## REQ-2370

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A Starlark runtime error MUST report the same mistake `v0.1.0` reports, in the
wording `starlark-rust` produces.

The wording isn't an interface a component depends on, and a table translating
it would track a dependency's internal strings and break the first time the
library adds a message; the mistake reported is part of parity (from
docs/spec/starlark.md:200-203 and docs/design/0.2.0-decisions.md §3.11, high).

Added during onboarding from the research on decision 8; the exemption was
stated in the specification with no identifier, and ADR-0029 decides it (from
docs/design/0.2.0-decisions.md:15-16, high).

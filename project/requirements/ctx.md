---
artifact: requirements
topic: ctx
revised: 2026-12-13
---

# Ctx

## REQ-2801

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ctx` MUST expose the six data properties `New` in `internal/ctx/ctx.go`
registers: `home`, `dry_run`, `component_dir`, `state_dir`, `shell`, and
`platform`.

The alternative was to expose more properties or fewer, which lost because every
component reads these six (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if parity with `v0.1.0` is abandoned (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-001` in `docs/spec/ctx.md`.

## REQ-2802

- class: functional
- status: superseded
- revised: 2026-12-13
- elaborates:
- verification: behavioural

`shell` MUST name the shell in a runtime hook phase.

The name is the base name of `$SHELL`, which is the login shell rather than
whatever spawned the process (from docs/spec/ctx.md, high). A component reads it
to choose between `set -gx` and `export`, so it has to be the shell that will
evaluate the line (from docs/spec/ctx.md, high). The alternative was to omit
`shell` outside a runtime hook phase, which lost because a component checking
`ctx.shell` would get attribute-not-found in place of `None` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity with
`v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-002` in `docs/spec/ctx.md`, its first obligation.

## REQ-2803

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`component_dir` MUST be the component's own source directory and `state_dir` its
persistent per-component directory.

A component writes state it wants to survive into the second (from
docs/spec/ctx.md, high). The alternative was one directory for both, which lost
because source is read-only and replaceable, while state persists across module
upgrades (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-003` in `docs/spec/ctx.md`.

## REQ-2810

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ctx` MUST expose exactly the twenty-four methods `New` registers, under those
names: `log`, `env`, `write_file`, `append_file`, `delete_file`, `copy_file`,
`symlink`, `remove_symlink`, `link_file`, `mkdir`, `read_file`, `file_exists`,
`list_dir`, `run`, `git_clone`, `download`, `defaults_write`, `plist_set`,
`prompt`, `emit`, `add_path`, `render`, `render_file`, and `which`.

The surface is frozen at what `v0.1.0` exposes, and a component written for
`v0.1.0` must run unchanged (from docs/spec/ctx.md, high). The alternative was
to add a method that would be useful, which lost for the reason REQ-2201 gives:
a component using it stops working on `v0.1.0` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it once the Go tree
is deleted, a condition the cutover has met without reversing the requirement
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-010` in `docs/spec/ctx.md`.

## REQ-2811

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unknown attribute MUST report attribute-not-found rather than raise an
internal error, matching `Attr` returning `(nil, nil)`.

The alternative was to raise on an unknown attribute, which lost because
Starlark's `hasattr` would error in place of returning false (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-011` in `docs/spec/ctx.md`.

## REQ-2812

- class: functional
- status: superseded
- revised: 2026-10-25
- elaborates:
- verification: behavioural

Every method MUST reject a relative path.

The alternative was to resolve a relative path against the component directory,
which lost because it is plausible and different from what `v0.1.0` does (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity with
`v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-012` in `docs/spec/ctx.md`, its first obligation.

## REQ-2813

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every mutating method MUST go through an `Op`.

No method may call `FileSystem` directly, because an effect that is not an `Op`
has no inverse; see REQ-2002 (from docs/spec/ctx.md, high). The alternative was
to let a method call `FileSystem`, which lost because that is an effect with no
inverse, a defect by construction (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-013` in `docs/spec/ctx.md`.

## REQ-2814

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A method MUST NOT branch on whether this is a dry run.

The `FileSystem` and `Executor` it was given decide that; see REQ-1411 (from
docs/spec/ctx.md, high). The alternative was to check `dry_run` per method,
which lost because that is `v0.1.0`, and one branch was missed (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The choice is argued at length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-014` in `docs/spec/ctx.md`.

## REQ-2820

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`run(cmd, args = [], env = {}, cwd = None, interactive = False)` MUST return a
value carrying `stdout`, `stderr`, and `exit_code`, under those names.

Component code branches on `exit_code`, so the shape is part of the API (from
docs/spec/ctx.md, high). The alternatives were to return a tuple or to raise on
failure, which lost because components index `stdout` and `exit_code` by name
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity
with `v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-020` in `docs/spec/ctx.md`.

## REQ-2821

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`which(name)` MUST return the resolved path or a falsey value when nothing
matches; see REQ-1632.

The alternative was to raise when the tool is absent, which lost because `which`
is a question, not an assertion (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-021` in `docs/spec/ctx.md`.

## REQ-2822

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`git_clone(url, dst, ref = None)` MUST build a `git` command and run it through
the `Executor`, rather than implementing a fetch.

The alternative was to implement a git client, which lost because a clone is one
command and a client is a project (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if `git` stops
being available where clones happen (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-022` in `docs/spec/ctx.md`.

## REQ-2823

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`download(url, dst, checksum = None)` MUST fetch over HTTPS.

The alternative was to download without journaling, which lost because an
interrupted run leaves a file the user did not have, with no undo (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-023` in `docs/spec/ctx.md`, its first obligation.

## REQ-2824

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`emit(text)` MUST write to stdout only during the `shell` and `login` phases.

This is how a component contributes to the shell environment, and stdout in any
other phase would corrupt a piped run; see REQ-1013 (from docs/spec/ctx.md,
high). The alternative was to always write to stdout, which lost because a piped
`apply` would emit shell code into the pipe (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if `emit` gets its
own channel (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-024` in `docs/spec/ctx.md`, its first obligation.

## REQ-2825

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`add_path(dir)` MUST prepend the directory to the `PATH` every later `run` in
this process sees.

It emits nothing: a component that installs a tool whose binary is not yet on
`PATH` calls it so the next `ctx.run` can find that binary, which is what
`starAddPath` does by setting the process environment (from docs/spec/ctx.md,
high). A component wanting a shell to see the directory calls `emit` itself
(from docs/spec/ctx.md, high). The alternative was to emit a shell statement,
which the name suggests, and it lost because the standard library calls
`add_path` so the next `ctx.run` finds a binary it just installed, and that
needs the process `PATH` (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a component needs the shell to see the directory and calls
`emit` (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-025` in `docs/spec/ctx.md`, its first obligation.

## REQ-2826

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`prompt(question)` MUST go through the `Interaction` trait, not read stdin
directly; see REQ-3260.

The alternative was to read stdin directly, which lost because a prompt in CI
blocks until the job times out (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-026` in `docs/spec/ctx.md`.

## REQ-2827

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`render(template_str, vars)` MUST substitute `{{name}}` for each key in `vars`
and return the result.

Neither writes anything: a component that wants the rendered text on disk passes
it to `write_file` (from docs/spec/ctx.md, high). `renderTemplate` refuses a
non-string value, and a component that passed an integer would otherwise get a
substitution that depends on Starlark's formatting (from docs/spec/ctx.md,
high). The alternatives were a full template language, or a `render_file` that
writes (from docs/design/0.2.0-requirement-tradeoffs.md, high). Substitution is
what components use, writing is the job of `write_file`, and `v0.1.0` returns a
string that the standard library passes on (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a component
needs conditionals in a template (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-027` in `docs/spec/ctx.md`, its first obligation.

## REQ-2828

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`append_file(dst, content, marker = None)` MUST accept a caller-supplied marker.

A component that re-runs with the same marker replaces its own block rather than
appending a second copy, which is why the argument exists; see REQ-2011 (from
docs/spec/ctx.md, high). The alternative was to always generate the marker,
which lost because a component re-running would append a second block in place
of replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-028` in `docs/spec/ctx.md`, its first obligation.

## REQ-2830

- class: functional
- status: superseded
- revised: 2026-10-25
- elaborates:
- verification: behavioural

In a read-only phase, `ctx` MUST expose no mutating method.

The read-only phases are in REQ-1012 (from docs/spec/ctx.md, high). No `verify`,
`install_check`, `upgrade_check` or `uninstall_check` hook in `meowctl-stdlib`
or in `dotmeow` calls a mutating method, which was checked rather than assumed
(from docs/spec/ctx.md, high). The alternative was to leave every phase with the
full `ctx`, as `v0.1.0` does, which lost because a `verify` that writes is a
check with a side effect, and nothing in the standard library or in `dotmeow`
does it (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a
component needs to write during a check (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-030` in `docs/spec/ctx.md`, its first obligation.

## REQ-2831

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

In a runtime hook phase, `ctx` MUST expose exactly the eight attributes
`ShellCtxAllowList` names: `emit`, `file_exists`, `list_dir`, `platform`,
`read_file`, `run`, `shell`, and `state_dir`.

A shell hook runs on every shell spawn and must have no persistent effect beyond
what it emits (from docs/spec/ctx.md, high). Every `shell` and `login` hook in
`meowctl-stdlib` and in `dotmeow` stays inside those eight, which was checked
rather than assumed (from docs/spec/ctx.md, high). The alternative was to give a
runtime hook the full `ctx`, which lost because it runs on every shell spawn,
and a write there runs thousands of times a day (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-031` in `docs/spec/ctx.md`.

## REQ-2832

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The restriction MUST be enforced by the value the hook receives, not by a check
inside each method.

The alternative was to check inside each method, which lost because that is
twenty-four checks, each a place to forget one (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-032` in `docs/spec/ctx.md`.

## REQ-2840

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A method called with a wrong argument type MUST name the method, the argument,
and the expected type.

The alternative was to pass the type error through, which lost because it says
"expected string" without the method or the argument (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-040` in `docs/spec/ctx.md`.

## REQ-2841

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A failed effect MUST propagate as a hook failure, which fails the component and
triggers rollback; see REQ-3030.

The alternative was to log and continue, which lost because a component would be
reported as installed when its writes failed (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-041` in `docs/spec/ctx.md`.

## REQ-2842

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`read_file` on a missing file MUST fail.

The two are how a component tests and then reads, and conflating them turns a
test into an error (from docs/spec/ctx.md, high). The alternative was to make
both fail, or both return false, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-042` in `docs/spec/ctx.md`, its first obligation.

## REQ-2843

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`run` MUST NOT fail on a non-zero exit; see REQ-1604.

A non-zero exit is information a hook reads, as when `brew list` exits 1 for a
package that isn't installed, and failing on it would make every interrogation
hook catch the error (from docs/design/0.2.0-requirement-tradeoffs.md:86 and
https://github.com/meowshed/meowctl/pull/58, high). It follows from REQ-1604
(from docs/design/0.2.0-requirement-tradeoffs.md:300, high).

Migrated from `R-CTX-043` in `docs/spec/ctx.md`.

## REQ-2844

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`remove_symlink` on a path that is not a symlink MUST fail; see REQ-1422.

A `remove_symlink` on a mistyped path would otherwise delete a real file the
user wrote (from docs/design/0.2.0-requirement-tradeoffs.md:73 and
docs/spec/fs.md:101-102, high). It follows from REQ-1422 (from
docs/design/0.2.0-requirement-tradeoffs.md:301, high).

Migrated from `R-CTX-044` in `docs/spec/ctx.md`.

## REQ-2872

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`download` MUST allow a transfer to take up to 5 minutes end to end.

`v0.1.0` bounds `ctx.download` at 5 minutes, apart from the 30 seconds its
module loaders get, because a tool archive is larger than a module (from
`git show v0.1.0:internal/ctx/methods.go` line 840, high). The shipped
`download` shares the one 30-second client, so a component whose download took a
minute under `v0.1.0` fails under `v0.2.0` (from
crates/meowctl-cli/src/run.rs:262 and crates/meowctl-net/src/real.rs:39-45,
high).

Added during onboarding to answer which timeout a download gets (BUG-0022).

## REQ-2900

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`shell` MUST be `None` in every other phase.

The name is the base name of `$SHELL`, which is the login shell rather than
whatever spawned the process (from docs/spec/ctx.md, high). A component reads it
to choose between `set -gx` and `export`, so it has to be the shell that will
evaluate the line (from docs/spec/ctx.md, high). The alternative was to omit
`shell` outside a runtime hook phase, which lost because a component checking
`ctx.shell` would get attribute-not-found in place of `None` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity with
`v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-002` in `docs/spec/ctx.md`, its second obligation.

## REQ-2901

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`platform` MUST be the same struct `platform()` returns; see REQ-2207 and
REQ-1013.

The name is the base name of `$SHELL`, which is the login shell rather than
whatever spawned the process (from docs/spec/ctx.md, high). A component reads it
to choose between `set -gx` and `export`, so it has to be the shell that will
evaluate the line (from docs/spec/ctx.md, high). The alternative was to omit
`shell` outside a runtime hook phase, which lost because a component checking
`ctx.shell` would get attribute-not-found in place of `None` (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity with
`v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-002` in `docs/spec/ctx.md`, its third obligation.

## REQ-2902

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every method MUST expand a leading `~`; see REQ-1022.

The alternative was to resolve a relative path against the component directory,
which lost because it is plausible and different from what `v0.1.0` does (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if parity with
`v0.1.0` is abandoned (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-012` in `docs/spec/ctx.md`, its second obligation.

## REQ-2903

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`download(url, dst, checksum = None)` MUST journal a `Download` op, so an
interrupted run restores what was at `dst`; see REQ-2016.

The alternative was to download without journaling, which lost because an
interrupted run leaves a file the user did not have, with no undo (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-023` in `docs/spec/ctx.md`, its second obligation.

## REQ-2904

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When a checksum is given it MUST be verified before anything is written, for the
reason REQ-2430 gives.

The alternative was to download without journaling, which lost because an
interrupted run leaves a file the user did not have, with no undo (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-023` in `docs/spec/ctx.md`, its third obligation.

## REQ-2905

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`emit(text)` MUST be a no-op outside the `shell` and `login` phases.

This is how a component contributes to the shell environment, and stdout in any
other phase would corrupt a piped run; see REQ-1013 (from docs/spec/ctx.md,
high). The alternative was to always write to stdout, which lost because a piped
`apply` would emit shell code into the pipe (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if `emit` gets its
own channel (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-024` in `docs/spec/ctx.md`, its second obligation.

## REQ-2906

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`add_path(dir)` MUST do nothing when the directory is already first.

It emits nothing: a component that installs a tool whose binary is not yet on
`PATH` calls it so the next `ctx.run` can find that binary, which is what
`starAddPath` does by setting the process environment (from docs/spec/ctx.md,
high). A component wanting a shell to see the directory calls `emit` itself
(from docs/spec/ctx.md, high). The alternative was to emit a shell statement,
which the name suggests, and it lost because the standard library calls
`add_path` so the next `ctx.run` finds a binary it just installed, and that
needs the process `PATH` (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if a component needs the shell to see the directory and calls
`emit` (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-025` in `docs/spec/ctx.md`, its second obligation.

## REQ-2907

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`render_file(src, vars)` MUST read `src` relative to `component_dir`, render it
the same way, and return the result.

Neither writes anything: a component that wants the rendered text on disk passes
it to `write_file` (from docs/spec/ctx.md, high). `renderTemplate` refuses a
non-string value, and a component that passed an integer would otherwise get a
substitution that depends on Starlark's formatting (from docs/spec/ctx.md,
high). The alternatives were a full template language, or a `render_file` that
writes (from docs/design/0.2.0-requirement-tradeoffs.md, high). Substitution is
what components use, writing is the job of `write_file`, and `v0.1.0` returns a
string that the standard library passes on (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a component
needs conditionals in a template (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-027` in `docs/spec/ctx.md`, its second obligation.

## REQ-2908

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`vars` MUST be a mapping of strings to strings.

Neither writes anything: a component that wants the rendered text on disk passes
it to `write_file` (from docs/spec/ctx.md, high). `renderTemplate` refuses a
non-string value, and a component that passed an integer would otherwise get a
substitution that depends on Starlark's formatting (from docs/spec/ctx.md,
high). The alternatives were a full template language, or a `render_file` that
writes (from docs/design/0.2.0-requirement-tradeoffs.md, high). Substitution is
what components use, writing is the job of `write_file`, and `v0.1.0` returns a
string that the standard library passes on (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a component
needs conditionals in a template (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-027` in `docs/spec/ctx.md`, its third obligation.

## REQ-2909

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Anything other than a mapping of strings to strings passed as `vars` MUST be an
error rather than being formatted.

Neither writes anything: a component that wants the rendered text on disk passes
it to `write_file` (from docs/spec/ctx.md, high). `renderTemplate` refuses a
non-string value, and a component that passed an integer would otherwise get a
substitution that depends on Starlark's formatting (from docs/spec/ctx.md,
high). The alternatives were a full template language, or a `render_file` that
writes (from docs/design/0.2.0-requirement-tradeoffs.md, high). Substitution is
what components use, writing is the job of `write_file`, and `v0.1.0` returns a
string that the standard library passes on (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a component
needs conditionals in a template (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-027` in `docs/spec/ctx.md`, its fourth obligation.

## REQ-2910

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`append_file(dst, content, marker = None)` MUST generate a marker when it is
absent.

A component that re-runs with the same marker replaces its own block rather than
appending a second copy, which is why the argument exists; see REQ-2011 (from
docs/spec/ctx.md, high). The alternative was to always generate the marker,
which lost because a component re-running would append a second block in place
of replacing its own (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-028` in `docs/spec/ctx.md`, its second obligation.

## REQ-2911

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A hook that tries to write in a read-only phase MUST get attribute-not-found
rather than a silent no-op.

The read-only phases are in REQ-1012 (from docs/spec/ctx.md, high). No `verify`,
`install_check`, `upgrade_check` or `uninstall_check` hook in `meowctl-stdlib`
or in `dotmeow` calls a mutating method, which was checked rather than assumed
(from docs/spec/ctx.md, high). The alternative was to leave every phase with the
full `ctx`, as `v0.1.0` does, which lost because a `verify` that writes is a
check with a side effect, and nothing in the standard library or in `dotmeow`
does it (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a
component needs to write during a check (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-CTX-030` in `docs/spec/ctx.md`, its second obligation.

## REQ-2912

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`file_exists` on a missing file MUST return false.

The two are how a component tests and then reads, and conflating them turns a
test into an error (from docs/spec/ctx.md, high). The alternative was to make
both fail, or both return false, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-CTX-042` in `docs/spec/ctx.md`, its second obligation.

## REQ-2913

- class: functional
- status: approved
- revised: 2026-10-25
- elaborates:
- verification: behavioural

`link_file(src, dst)` MUST read `src` as a path relative to `component_dir`,
and refuse an absolute `src`.

A component ships the file it links beside its `.star` file, so `src` names a
file in the component and `dst` names a place on the machine. `v0.1.0` joins
`src` onto `ComponentDir` and refuses an absolute one in `starLinkFile`, and
the corpus depends on it: dotmeow and meowctl-stdlib make 48 `ctx.link_file`
calls with a relative `src`, such as `ctx.link_file("config", d + "/config")`
in `@dotmeow//components/git-config`.

## REQ-2914

- class: functional
- status: approved
- revised: 2026-10-25
- elaborates:
- verification: behavioural
- supersedes: [REQ-2812]

Every method MUST reject a relative path, except the `src` of `link_file` and
`render_file`, which REQ-2913 and REQ-2907 read relative to `component_dir`.

A hook has no defined working directory, so any other relative path has
nothing to resolve against. REQ-2812 rejected every relative path because it
took resolving against the component directory to differ from `v0.1.0`, but
`v0.1.0` resolves exactly these two sources that way, in `starLinkFile` and
`starRenderFile`.

## REQ-2915

- class: functional
- status: approved
- revised: 2026-10-25
- elaborates:
- verification: behavioural
- supersedes: [REQ-2830]

In a read-only phase, `ctx` MUST expose no mutating method other than
`add_path`.

`add_path` changes only the `PATH` later `ctx.run` calls in this run see, so a
check that calls it changes nothing outside meowctl, and 100 meowctl-stdlib
`verify` hooks call it to find the tools mise installed. ADR-0051 records the
decision; REQ-2830 left `add_path` off on a count that missed those hooks.

## REQ-2940

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ctx.download` MUST NOT write any bytes whose hash differs from the given
checksum.

A check after the write has already put untrusted bytes on disk, so the hash is
compared before anything is journalled or written.

Added during onboarding from the failure-path research; the shipped method holds
this, and a test checks it (from crates/meowctl-ctx/src/value.rs:664-704 and
crates/meowctl-ctx/tests/surface.rs:503, high).

## REQ-2941

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ctx.run` MUST report `exit_code` as `-1` for a process that ended without an
exit code.

Components compare against `-1`, and `v0.1.0` returns it, because Go's
`ExitCode()` does for a process killed by a signal (from
crates/meowctl-ctx/src/value.rs:262-280, medium: the parity claim is a test
comment).

Added during onboarding from the failure-path research; the shipped method
returns `-1`, and no test covers it (from
crates/meowctl-ctx/src/value.rs:262-280, high).

## REQ-2950

- class: functional
- status: approved
- revised: 2026-12-13
- elaborates: SPC-2800
- verification: behavioural
- supersedes: [REQ-2802]

In a runtime hook phase, `ctx.shell` MUST name the shell from `MEOWCTL_SHELL`
when that variable is set and non-empty, and otherwise fall back to the base
name of `$SHELL`.

Every integration snippet `shell <shell>` emits exports `MEOWCTL_SHELL` before
invoking `meowctl hook shell`, so reading `MEOWCTL_SHELL` first names the shell
that will evaluate the emitted code even when `$SHELL` still points at a
different login shell or is unset (BUG-0130). Falling back to the base name of
`$SHELL` preserves behaviour when a user runs `meowctl hook shell` or
`meowctl hook login` directly without the snippet. REQ-2802, which this
supersedes, read only `$SHELL`, causing a shell such as `fish` started under
`SHELL=/bin/zsh` to evaluate zsh syntax.

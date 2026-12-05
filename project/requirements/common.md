---
artifact: requirements
topic: common
revised: 2026-12-05
---

# Common

## REQ-1001

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `ComponentId` MUST be constructible from the three forms `v0.1.0` accepts: a
bare name (`neovim`), a registry-qualified path (`@stdlib//components/zsh`), and
a GitHub-qualified path (`github.com/owner/repo//components/zsh`).

The alternative was one string type for a component, which lost because the
three syntaxes have different resolution rules and a string can't say which it
holds, and the record says it never reverses, because the three forms are in
every user's `init.star` (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-COMMON-001` in `docs/spec/common.md`, its first obligation.

## REQ-1002

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `ComponentId` MUST expose the module key its source belongs to: `dotmeow` for
`@dotmeow//path`, `github.com/o/r` for `github.com/o/r//path`, and nothing for a
bare name.

This is the key used to look an entry up in a lock file, and
`internal/cli/apply.go`'s `moduleKeyFromComponentURL` is the behaviour to
reproduce (from docs/spec/common.md, high). The alternative was computing the
module key at each call site, which lost because `apply.go` computes it once and
four callers re-derive it, and each is a place to get `//` splitting wrong;
revisit it if the lock stops being keyed by module (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-002` in `docs/spec/common.md`.

## REQ-1003

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `ModuleRef` MUST distinguish a registry module, named by a bare identifier,
from a GitHub module, named `github:owner/repo@ref`.

The alternative was accepting any string as a `ModuleRef`, which lost because a
malformed ref becomes a registry lookup for a nonsense name and a confusing 404,
and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-003` in `docs/spec/common.md`, its first obligation.

## REQ-1004

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `Integrity` MUST hold a W3C Subresource Integrity hash in the form
`sha384-<base64>`.

This is what `deps.lock` stores; see [REQ-1220] (from docs/spec/common.md,
high). The alternative was storing integrity as a plain string, which lost
because an unvalidated hash compares unequal forever and looks like tampering;
revisit it if Subresource Integrity is replaced by another hash format (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-004` in `docs/spec/common.md`, its first obligation.

## REQ-1005

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Computing an `Integrity` from bytes MUST live with the type: SHA-384 in standard
base64, which is what `computeSRI` in `internal/starlark/loader/github.go`
produces and what every published `index.toml` carries.

Two things hash bytes, the module cache and `ctx.download`, and an
implementation each is how a tool ends up with two encodings of the same hash
and no way to tell them apart (from docs/spec/common.md, high). The alternative
was hashing where the bytes are, in the cache and in `ctx.download`, which lost
because two implementations of one hash is how a tool ends up with two encodings
of it and no way to tell a mismatch from a spelling, and the record expects
nothing to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-005` in `docs/spec/common.md`.

## REQ-1006

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A `ComponentId` MUST expose its logical name: the last path segment of a
qualified form, and the whole of a bare one.

So `@stdlib//components/node` and `github://o/r//components/node` are both
`node` (from docs/spec/common.md, high). This is the name an `after` list refers
to and the key a lock entry and a sentinel record use, and `logicalName` in
`internal/starlark/accumulator.go` is the behaviour (from docs/spec/common.md,
high). The alternative was computing the logical name at each call site, which
lost because `v0.1.0` has one helper and four places that re-derive it, each a
place to get `//` splitting wrong, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-006` in `docs/spec/common.md`.

## REQ-1010

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Phase` MUST have exactly the thirteen variants `v0.1.0` defines in
`internal/lifecycle/runner.go`: `install_check`, `install`, `install_configure`,
`update`, `upgrade_check`, `upgrade`, `upgrade_configure`, `uninstall_check`,
`uninstall`, `uninstall_cleanup`, `shell`, `login`, and `verify`.

The names are the hook names a component author writes, and they appear in
`state.toml` (from docs/spec/common.md, high). The alternative was fewer,
coarser phases, which lost because thirteen is what components already export as
hook names, and merging any breaks files; revisit it if hook names change, which
breaks parity (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-010` in `docs/spec/common.md`, its first obligation.

## REQ-1011

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`PhaseSet` MUST have the five variants `install`, `update`, `upgrade`,
`uninstall`, and `verify`, each yielding its phases in the order
`internal/lifecycle/runner.go` gives: `install` yields `install_check`,
`install`, `install_configure`; `update` yields `update`; `upgrade` yields
`upgrade_check`, `upgrade`, `upgrade_configure`; `uninstall` yields
`uninstall_check`, `uninstall`, `uninstall_cleanup`; `verify` yields `verify`.

The alternative was letting each command list its own phases, which lost because
the mapping is fixed and duplicating it is how a phase gets dropped from one
command; revisit it if a command needs a phase set of its own (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-011` in `docs/spec/common.md`.

## REQ-1012

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Phase` MUST report whether it is read-only. The read-only phases are
`install_check`, `upgrade_check`, `uninstall_check`, and `verify`.

A read-only phase gets a restricted `ctx`; see [REQ-2830] (from
docs/spec/common.md, high). `v0.1.0` never asks whether a phase is read-only,
and every hook in every phase gets the full `ctx`, so the four names are what
the phases mean, not what a Go identifier says (from docs/spec/common.md, high).
The alternative was checking the phase name at each call site, which lost
because `v0.1.0` does, in `methods.go`, and the set has to agree with `ctx` and
the executor; revisit it if read-only stops being a property of the phase (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-012` in `docs/spec/common.md`.

## REQ-1013

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Phase` MUST report whether it is a runtime hook phase. The runtime hook phases
are `shell` and `login`.

Only in those phases does `ctx.emit` write to stdout; see [REQ-2824] (from
docs/spec/common.md, high). The alternative was treating `emit` as always on,
which lost because emitting outside a hook phase writes into a piped run's
stdout; revisit it if `emit` gets its own channel (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-013` in `docs/spec/common.md`.

## REQ-1020

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The config directory MUST resolve to `$MEOWCTL_CONFIG` when set, then
`$XDG_CONFIG_HOME/meowctl`, then `~/.config/meowctl`, in that order. The
`--config` flag overrides all of them; see [REQ-3404].

`$MEOWCTL_CONFIG` is a deliberate change, because `internal/cli/config.go`
doesn't consult it and the compat corpus needs to point two binaries at one
configuration without a flag on every invocation (from docs/spec/common.md,
high). The alternative was resolving exactly as `v0.1.0` does, which lost
because the corpus needs two binaries on one config without a flag per call;
revisit it if the corpus stops needing it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-020` in `docs/spec/common.md`.

## REQ-1021

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The module cache directory MUST resolve to `$XDG_CACHE_HOME/meowctl/modules`,
falling back to `~/.cache/meowctl/modules`.

`cacheDir` in `internal/cli/sync.go` uses the fallback unconditionally and never
reads `$XDG_CACHE_HOME`, so a machine that relocates its cache still has
`v0.1.0` writing to the default (from docs/spec/common.md, high). Honouring the
variable is a deliberate change, and it is why the compatibility corpus can't
share a cache with `v0.1.0` through that variable (from docs/spec/common.md,
high). The alternative was hard-coding `~/.cache`, as `cacheDir` does, which
lost because XDG is already honoured for config, and splitting the convention
means a machine that relocated its cache still has meowctl writing to the
default, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-021` in `docs/spec/common.md`.

## REQ-1022

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Path resolution MUST expand a leading `~` to the home directory, matching
`expandPath` in `internal/ctx/methods.go`.

`requirePath` rejects only the empty string, so `v0.1.0` accepts a relative path
and resolves it against whatever the process working directory happens to be
(from docs/spec/common.md, high). A hook has no defined working directory, so
that result is unpredictable, and refusing is a deliberate change (from
docs/spec/common.md, high). `~user` is refused for the same reason, because
`expandPath` passes it through, which creates a directory literally named
`~user` (from docs/spec/common.md, high). The alternative was accepting relative
paths and `~user`, as `v0.1.0` does, which lost because a hook has no defined
working directory, so a relative path resolves somewhere its author can't
predict, and `~user` becomes a directory literally named `~user`; revisit it if
a hook gains a defined working directory (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-022` in `docs/spec/common.md`, its first obligation.

## REQ-1023

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The home directory MUST come from `$HOME`, and from `$USERPROFILE` when `$HOME`
is unset on Windows.

`os.UserHomeDir`, which `v0.1.0` calls, reads `$USERPROFILE` on Windows and
`$HOME` everywhere else (from docs/spec/common.md, high). Reading only `$HOME`
makes every invocation on Windows fail before it does anything, which is what
the test matrix caught once a test ran the binary rather than a function (from
docs/spec/common.md, high). The alternative was reading `$HOME` everywhere,
which lost because Windows doesn't set it, so every invocation there fails
before it does anything, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Its tests run only on a Windows host: CI runs on Linux only and `mise run
check-windows` only compiles, so the evidence still missing is a Windows CI job
(from CLAUDE.md, high).

Migrated from `R-COMMON-023` in `docs/spec/common.md`, its first obligation.

## REQ-1030

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The error taxonomy MUST map onto the exit codes `v0.1.0` defines in
`internal/cli/errors.go`, and no others: 0 for success, 1 for a general error, 2
for a usage error, 3 for a configuration error (a malformed `init.star`, a
missing component, a legacy layout), and 4 for a module error (a fetch that
failed, an integrity hash that did not match).

The alternative was richer exit codes, which lost because scripts already branch
on these five, and adding codes changes behaviour silently; revisit it if a
caller needs to distinguish a case these merge (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-030` in `docs/spec/common.md`.

## REQ-1031

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every crate's error enum MUST be convertible to an exit code.

The alternative was letting crates choose codes, which lost because that is how
`v0.1.0` spreads `exitErrorf` through the CLI layer, and a crate that knows its
exit code knows about a process, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-031` in `docs/spec/common.md`, its first obligation.

## REQ-1032

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error that has a source location MUST carry it as a span into the file it
came from, so `meowctl-cli` can render a diagnostic that points at the line.

`v0.1.0` couldn't do this, and its Starlark errors name a file and nothing more
(from docs/spec/common.md, high). The alternative was errors that carry a
message only, which lost because `v0.1.0` does that, and a Starlark mistake
reports a file and no line, and the record says it never reverses, because M0
showed the span is free (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-032` in `docs/spec/common.md`.

## REQ-1040

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Event` enum MUST cover everything a command produces that a sink renders.
At minimum: `PlanComputed`, `PhaseStarted`, `PhaseFinished`, `ComponentStarted`,
`ComponentSkipped`, `ComponentFinished`, `OpApplied`, `ProcessStarted`,
`ProcessOutput`, `ProcessFinished`, `TerminalRequested`, `TerminalReleased`,
`Diagnostic`, and `Message { severity, text }`.

The alternative was a smaller event set, extended when needed, which lost
because a sink can't show what isn't emitted, and the engine is the awkward
place to add one later; revisit it if an event proves unused after the sinks
exist (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-040` in `docs/spec/common.md`.

## REQ-1041

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `Event` MUST be serializable to JSON, because `JsonSink` emits one object per
event; see [REQ-3230].

`JsonSink` emits one object per event (from docs/spec/common.md, high). The
alternative was serialising only what `JsonSink` needs, which lost because two
representations of one event drift; revisit it if JSON output is dropped (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-041` in `docs/spec/common.md`.

## REQ-1042

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Message` MUST be the only variant carrying unstructured text.

The alternative was allowing free text anywhere, which lost because it is how
`Writer.Log` made `v0.1.0`'s output unstructurable; revisit it if a case appears
that genuinely has no structure and no severity (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-042` in `docs/spec/common.md`, its first obligation.

## REQ-1043

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Event` MUST NOT carry a rendered string, a colour, a glyph, or a width.

Those are the sink's decisions, and an event that carries one makes the JSON
sink emit terminal decoration (from docs/spec/common.md, high). The alternative
was letting the engine pick a glyph, which lost because then `JsonSink` emits
terminal decoration and the engine holds a theme, and the record expects nothing
to reverse it (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-043` in `docs/spec/common.md`.

## REQ-1044

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Event` set MUST include `ShellLine` and `PathPrepended`, which `ctx.emit`
and `ctx.add_path` produce.

Both are effects on the process rather than on the filesystem, and `ctx` reaches
every effect through something it was given; see [REQ-2824] and [REQ-2825] (from
docs/spec/common.md, high). `v0.1.0` writes to stdout and calls `setenv` from
inside the method, which is why neither can be dry-run, rendered as JSON, or
tested without a process (from docs/spec/common.md, high). The alternative was
letting `ctx` write to stdout and call `setenv`, as `v0.1.0` does, which lost
because neither can then be dry-run, rendered as JSON, or tested without a
process, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-044` in `docs/spec/common.md`.

## REQ-1050

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Parsing any identifier from an untrusted string MUST return an error rather than
panic.

The inputs reach this crate from config files and lock files, both of which a
user edits (from docs/spec/common.md, high). The alternative was panicking on
malformed input, which lost because these strings come from files users edit,
and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-050` in `docs/spec/common.md`.

## REQ-1051

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Constructing a `Phase` from a string that names no phase MUST fail.

A `state.toml` written by a newer version can contain one; see [REQ-1241] (from
docs/spec/common.md, high). The alternative was mapping an unknown phase to a
default, which lost because a `state.toml` from a newer build would be silently
misread, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-051` in `docs/spec/common.md`.

## REQ-1100

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Display` of a `ComponentId` MUST reproduce the input exactly.

The alternative was one string type for a component, which lost because the
three syntaxes have different resolution rules and a string can't say which it
holds, and the record says it never reverses, because the three forms are in
every user's `init.star` (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-COMMON-001` in `docs/spec/common.md`, its second obligation.

## REQ-1101

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Parsing a string that is neither a registry module nor a GitHub module as a
`ModuleRef` MUST fail rather than produce a registry module with a strange name.

The alternative was accepting any string as a `ModuleRef`, which lost because a
malformed ref becomes a registry lookup for a nonsense name and a confusing 404,
and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-003` in `docs/spec/common.md`, its second obligation.

## REQ-1102

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An `Integrity` MUST reject a string that is not a W3C Subresource Integrity hash
in the form `sha384-<base64>`.

This is what `deps.lock` stores; see [REQ-1220] (from docs/spec/common.md,
high). The alternative was storing integrity as a plain string, which lost
because an unvalidated hash compares unequal forever and looks like tampering;
revisit it if Subresource Integrity is replaced by another hash format (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-004` in `docs/spec/common.md`, its second obligation.

## REQ-1103

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The string form of `Phase` MUST match the names of the thirteen `v0.1.0` phases
exactly, because they are the hook names a component author writes and they
appear in `state.toml`.

The names are the hook names a component author writes, and they appear in
`state.toml` (from docs/spec/common.md, high). The alternative was fewer,
coarser phases, which lost because thirteen is what components already export as
hook names, and merging any breaks files; revisit it if hook names change, which
breaks parity (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-010` in `docs/spec/common.md`, its second obligation.

## REQ-1104

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Path resolution MUST reject a path that is not absolute once expanded.

`requirePath` rejects only the empty string, so `v0.1.0` accepts a relative path
and resolves it against whatever the process working directory happens to be
(from docs/spec/common.md, high). A hook has no defined working directory, so
that result is unpredictable, and refusing is a deliberate change (from
docs/spec/common.md, high). `~user` is refused for the same reason, because
`expandPath` passes it through, which creates a directory literally named
`~user` (from docs/spec/common.md, high). The alternative was accepting relative
paths and `~user`, as `v0.1.0` does, which lost because a hook has no defined
working directory, so a relative path resolves somewhere its author can't
predict, and `~user` becomes a directory literally named `~user`; revisit it if
a hook gains a defined working directory (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-022` in `docs/spec/common.md`, its second obligation.

## REQ-1105

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A path that escapes the directory it was resolved against MUST be rejected
rather than silently normalised.

`requirePath` rejects only the empty string, so `v0.1.0` accepts a relative path
and resolves it against whatever the process working directory happens to be
(from docs/spec/common.md, high). A hook has no defined working directory, so
that result is unpredictable, and refusing is a deliberate change (from
docs/spec/common.md, high). `~user` is refused for the same reason, because
`expandPath` passes it through, which creates a directory literally named
`~user` (from docs/spec/common.md, high). The alternative was accepting relative
paths and `~user`, as `v0.1.0` does, which lost because a hook has no defined
working directory, so a relative path resolves somewhere its author can't
predict, and `~user` becomes a directory literally named `~user`; revisit it if
a hook gains a defined working directory (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-022` in `docs/spec/common.md`, its third obligation.

## REQ-1106

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Neither `$HOME` nor `$USERPROFILE` being set MUST be an error rather than a
guess.

`os.UserHomeDir`, which `v0.1.0` calls, reads `$USERPROFILE` on Windows and
`$HOME` everywhere else (from docs/spec/common.md, high). Reading only `$HOME`
makes every invocation on Windows fail before it does anything, which is what
the test matrix caught once a test ran the binary rather than a function (from
docs/spec/common.md, high). The alternative was reading `$HOME` everywhere,
which lost because Windows doesn't set it, so every invocation there fails
before it does anything, and the record expects nothing to reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-023` in `docs/spec/common.md`, its second obligation.

## REQ-1107

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

The conversion from an error enum to an exit code MUST be the only place a code
is chosen.

The alternative was letting crates choose codes, which lost because that is how
`v0.1.0` spreads `exitErrorf` through the CLI layer, and a crate that knows its
exit code knows about a process, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high).

No check holds this yet, because crate dependencies let every crate reach
`std::process::exit` and `std::process::ExitCode`; the evidence still missing is
`exit = "deny"` in the workspace lints and a clippy `disallowed-types` entry for
`std::process::ExitCode`, allowed only in `meowctl-cli` (from Cargo.toml and
clippy.toml, high).

Migrated from `R-COMMON-031` in `docs/spec/common.md`, its second obligation.

## REQ-1108

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

A crate below `meowctl-cli` MUST NOT choose the exit code for an error it
returns.

The alternative was letting crates choose codes, which lost because that is how
`v0.1.0` spreads `exitErrorf` through the CLI layer, and a crate that knows its
exit code knows about a process, and the record expects nothing to reverse it
(from docs/design/0.2.0-requirement-tradeoffs.md, high). What the rule forbids
is choosing a code where an error is raised, not holding the table:
`meowctl-common` holds the one table from `Severity` to a code, because it sits
below both the binary and the crates that classify, and only `meowctl-cli`
calls it (from crates/meowctl-common/src/error.rs:30-40,
crates/meowctl-cli/src/run.rs:36 and :71, high). The rewrite plan puts the
exit codes in `meowctl-common` on purpose (from
docs/design/0.2.0-rust-rewrite.md:323, high).

Onboarding narrowed the wording from forbidding such a crate to name an exit
code, which the shipped table breaks literally, to what the trade-off rows for
R-COMMON-031 and R-CLI-030 reject (from
docs/design/0.2.0-requirement-tradeoffs.md:46 and :406, high).

No check holds this yet, because crate dependencies let every crate reach
`std::process::exit` and `std::process::ExitCode`; the evidence still missing is
`exit = "deny"` in the workspace lints and a clippy `disallowed-types` entry for
`std::process::ExitCode`, allowed only in `meowctl-cli` (from Cargo.toml and
clippy.toml, high).

Migrated from `R-COMMON-031` in `docs/spec/common.md`, its third obligation.

## REQ-1109

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Message` MUST carry a severity.

The alternative was allowing free text anywhere, which lost because it is how
`Writer.Log` made `v0.1.0`'s output unstructurable; revisit it if a case appears
that genuinely has no structure and no severity (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-042` in `docs/spec/common.md`, its second obligation.

## REQ-1110

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Anything a sink needs to render differently from other text MUST be its own
variant rather than a formatted string.

The alternative was allowing free text anywhere, which lost because it is how
`Writer.Log` made `v0.1.0`'s output unstructurable; revisit it if a case appears
that genuinely has no structure and no severity (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-COMMON-042` in `docs/spec/common.md`, its third obligation.

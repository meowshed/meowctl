---
artifact: requirements
topic: tui
revised: 2026-12-05
---

# Tui

## REQ-3201

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

One glyph MUST mean the same thing in every command.

A component that installed, a check that passed, and a dependency that resolved
carry the same success mark (from docs/spec/tui.md, high). The alternative was
per-command vocabularies, which lost because `v0.1.0` had four before the design
system, and a glyph meant different things in each (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-001` in `docs/spec/tui.md`.

## REQ-3202

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Output MUST use at most two levels of indent: column zero for the command
speaking about itself, two spaces for an item, and captured subprocess output
indented under its item and dimmed.

The alternative was nesting to the structure's depth, which lost because the
component graph is deep, and output that mirrors it stops being scannable (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-002` in `docs/spec/tui.md`.

## REQ-3203

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Colour MUST be redundant.

The alternative was encoding state in colour, which lost because a pipe,
`NO_COLOR`, or a monochrome terminal would lose information (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-003` in `docs/spec/tui.md`, its first obligation.

## REQ-3204

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A sink MUST NOT put the terminal into raw mode.

Hooks shell out to commands that need the real terminal, and the renderer's job
is to stand down rather than to own it (from docs/spec/tui.md, high). The
alternative was taking raw mode for a better renderer, which lost because hooks
shell out to commands that need the real terminal (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if hooks stop
being able to run interactive commands (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-004` in `docs/spec/tui.md`.

Onboarding reworded the source's "No ... MUST" to MUST NOT, because the record's
check refuses a negated subject; the meaning is unchanged.

## REQ-3210

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Four sinks MUST consume the same stream: `LiveSink` for a capable terminal,
`PlainSink` for everything else, `JsonSink` for `--format json`, and `ShellSink`
for `meowctl hook`.

An earlier draft named three, and `ShellSink` was missed because `hook` was the
last command to be written (from docs/spec/tui.md, high). `ShellSink` is not a
rendering of a run at all, because its output is evaluated by a shell (from
docs/spec/tui.md, high). The alternative was one sink with mode flags, which
lost because the sinks differ in structure, not in decoration, and flags would
fork every method (from docs/design/0.2.0-requirement-tradeoffs.md, high).
Revisit it if a new output mode differs from an existing sink only in decoration
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off row said
"a fourth output mode is mostly like an existing one" and predates `ShellSink`,
which is the fourth and is like none of the others, because it drops every
event except `ShellLine`; onboarding restated the condition (from
crates/meowctl-tui/src/sink.rs:265-298 and
https://github.com/meowshed/meowctl/pull/82, high).

Migrated from `R-TUI-010` in `docs/spec/tui.md`.

## REQ-3211

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A sink MUST be chosen once per command, from the detected capabilities and the
flags.

The alternative was re-detecting per event, which lost because output would
change shape mid-run (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-011` in `docs/spec/tui.md`, its first obligation.

## REQ-3212

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every sink that renders a run MUST render every event.

A sink that silently drops a variant makes a command's output depend on where it
runs (from docs/spec/tui.md, high). The alternative was letting a sink drop what
it cannot show, which lost because a command's output would depend on where it
runs (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-012` in `docs/spec/tui.md`, its first obligation.

## REQ-3213

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ShellSink` MUST NOT be selectable by a flag.

`hook` chooses `ShellSink` (from docs/spec/tui.md, high). The alternative was
letting `--format json` on `hook` emit shell code, which lost because a program
reading events is not a shell evaluating them, and one of the two would get the
wrong thing (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-013` in `docs/spec/tui.md`, its first obligation.

## REQ-3220

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`LiveSink` MUST redraw its region in place.

`internal/tui/live.go` in `v0.1.0` is the behaviour, including capping the
region to the viewport so the arithmetic cannot exceed it (from
docs/spec/tui.md, high). The alternative was append-only output everywhere,
which lost because the live renderer is the reason progress is readable on a
terminal (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-020` in `docs/spec/tui.md`, its first obligation.

## REQ-3221

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Captured subprocess output MUST appear under its component while the process
runs.

The alternative was showing output after the process exits, which lost because a
long install would show nothing while it runs (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-021` in `docs/spec/tui.md`.

## REQ-3222

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

On `TerminalRequested`, `LiveSink` MUST erase its region, restore the cursor,
and write nothing until `TerminalReleased`; see REQ-1621.

The alternative was drawing on during a subprocess, which lost because that
makes two writers to one terminal (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-022` in `docs/spec/tui.md`.

## REQ-3223

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The cursor MUST be restored on exit, on interruption, and on suspension.

A command that exits with a hidden cursor leaves the user's shell broken (from
docs/spec/tui.md, high). A signal arrives at the process rather than at the
sink, so `meowctl-cli` installs the handler and calls the sink; see REQ-3414
(from docs/spec/tui.md, high). The alternative was restoring the cursor on the
normal exit path only, which lost because a Ctrl-C leaves the shell with no
cursor (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-023` in `docs/spec/tui.md`, its first obligation.

## REQ-3224

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Sub-work within a component, such as packages being installed, MUST be shown on
the component's own status line rather than by indenting further, so REQ-3202
holds.

The alternative was indenting sub-work, which lost because it breaks the
two-indent rule that makes output scannable (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if sub-work
becomes important enough to justify a third level (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-024` in `docs/spec/tui.md`.

## REQ-3225

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The terminal width MUST be re-read per frame, so a resize is picked up without a
signal handler.

`Caps.Size` does this (from docs/spec/tui.md, high). The alternative was reading
the width once, which lost because a resize mid-apply corrupts every frame after
it (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a
signal handler is added (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-025` in `docs/spec/tui.md`.

## REQ-3226

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The spinner MUST advance on the events the sink receives.

`v0.1.0` animates the spinner from a goroutine, which means a renderer owns a
thread, a mutex and a shutdown path, and a test of the output has to wait for
wall-clock time to pass (from docs/spec/tui.md, high). The cost is real and
bounded: a component whose subprocess runs silently for a minute shows a still
spinner for that minute, and since captured output and every other event redraw
it, the case is a command that produces nothing at all (from docs/spec/tui.md,
high). The alternative was animating from a timer thread, as `v0.1.0` does,
which lost because a renderer that owns a thread owns a mutex and a shutdown
path, and its output cannot be tested without waiting (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a silent
long-running command is common enough to notice (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-026` in `docs/spec/tui.md`, its first obligation.

## REQ-3230

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`JsonSink` MUST emit one JSON object per event, one per line, in the order the
events arrived.

The alternative was one JSON document at the end, which lost because a consumer
could not stream, and a killed run would emit nothing (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-030` in `docs/spec/tui.md`.

## REQ-3231

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`JsonSink` MUST emit no colour, no glyph, and no padding.

`JsonSink` is the interface another program reads; see REQ-1043 (from
docs/spec/tui.md, high). The alternative was including the rendered line, which
lost because a consumer would parse terminal decoration (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-031` in `docs/spec/tui.md`.

## REQ-3232

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every command MUST support `--format json`.

In `v0.1.0` only `doctor` has a JSON form, hand-written; here it falls out of
the sink (from docs/spec/tui.md, high). The alternative was porting
`doctor --json` as a special case, which lost because every other command stays
unscriptable and the corpus has nothing to diff (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-032` in `docs/spec/tui.md`.

## REQ-3240

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Detection MUST resolve four things independently: whether the destination is a
terminal, whether motion is allowed, whether the locale advertises UTF-8, and
the colour depth.

The alternative was one "is a terminal" flag, which lost because a CI job with a
pty, a UTF-8 pipe, and a 16-colour terminal each need a different answer (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-040` in `docs/spec/tui.md`.

## REQ-3241

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Motion MUST be disabled for a pipe, for `TERM` unset or `dumb`, and when `CI` is
set, even when a pty is present.

`DetectCaps` is deliberately conservative here, and cursor movement written into
a CI transcript is unreadable (from docs/spec/tui.md, high). The alternative was
trusting the pty, which lost because cursor movement in a CI transcript is
unreadable (from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it
if a CI provider renders motion properly and users ask (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-041` in `docs/spec/tui.md`.

## REQ-3242

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`NO_COLOR` MUST disable colour.

The alternative was assuming truecolor, which lost because that produces garbage
on a 16-colour terminal (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-042` in `docs/spec/tui.md`, its first obligation.

## REQ-3243

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A non-UTF-8 locale MUST select the ASCII glyph set.

The alternative was always using Unicode, which lost because replacement
characters would appear where the status glyph should be (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-043` in `docs/spec/tui.md`, its first obligation.

## REQ-3244

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`MEOWCTL_OUTPUT` MUST override detection with `live` or `plain`.

`ParseMode` does this in `v0.1.0`, and failing mid-apply over a typo in an
environment variable is the behaviour to avoid (from docs/spec/tui.md, high).
The alternative was failing on an unrecognised value, which lost because a typo
in an environment variable would fail an apply mid-run (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-044` in `docs/spec/tui.md`, its first obligation.

## REQ-3245

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`COLORTERM` naming `truecolor` or `24bit` MUST select the 24-bit depth, and a
`TERM` containing `256` the 256-colour one.

These two variables are how a terminal reports what it takes, which is the
"reports" in REQ-3308 (from docs/spec/tui.md, high). A reader whose theme looks
wrong needs to know which variable to check, and a `COLORTERM` this misreads is
indistinguishable from a palette that is simply ugly (from docs/spec/tui.md,
high). The alternative was leaving "the depth the terminal reports" abstract,
which lost because a reader whose colours look wrong needs to know which
variable to check (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-045` in `docs/spec/tui.md`, its first obligation.

## REQ-3246

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`CLICOLOR_FORCE`, set to anything but `0`, MUST turn colour back on for a
destination that is not a terminal.

A caller that renders meowctl's output itself -- a CI log viewer, a pager
invoked deliberately -- has no way to say so otherwise, because from here it
looks exactly like a pipe to a file (from docs/spec/tui.md, high). The
precedence is the convention's: `NO_COLOR` is a user saying they do not want
colour anywhere, and that outranks a caller saying this particular pipe can take
it (from docs/spec/tui.md, high). The alternative was never colouring a pipe,
which lost because a caller rendering the output itself looks exactly like a
pipe to a file from here (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-046` in `docs/spec/tui.md`, its first obligation.

## REQ-3250

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The palette MUST be data rather than colours at call sites, with the Catppuccin
values as the built-in default.

The alternative was compiling the palette in, which lost because a user whose
terminal clashes with Catppuccin has no recourse (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-050` in `docs/spec/tui.md`, its first obligation.

## REQ-3251

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Call sites MUST name a role, never a colour, so the palette changes in one
place.

The alternative was naming colours at call sites, which lost because changing
the palette means touching every call site (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-051` in `docs/spec/tui.md`.

## REQ-3252

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A theme file that is malformed MUST warn and fall back to the default, not fail
the command.

Nobody's apply should stop because their colours are wrong (from
docs/spec/tui.md, high). The alternative was failing on a bad theme, which lost
because nobody's apply should stop over colours (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-052` in `docs/spec/tui.md`.

## REQ-3253

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The theme file MUST be `theme.toml` in the configuration directory.

The alternative was a file of its own under `$XDG_CONFIG_HOME`, which lost
because a user who moves their configuration between machines expects their
colours to come with it (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-053` in `docs/spec/tui.md`, its first obligation.

## REQ-3254

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A role the theme file does not name MUST keep its default, so a user who wants
one colour changed writes one table.

The alternative was mixing a named role's missing numbers with the default,
which lost because three numbers and a fourth chosen for you is a colour nobody
picked (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-054` in `docs/spec/tui.md`, its first obligation.

## REQ-3255

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Theme parsing MUST NOT read a file.

`meowctl-tui` depends on `meowctl-common` and on nothing else in the workspace,
so it takes the text and the caller brings it; see REQ-3410 (from
docs/spec/tui.md, high). The alternative was giving `meowctl-tui` a
`FileSystem`, which lost because it would be its only workspace dependency
beyond `meowctl-common`, for one read (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-055` in `docs/spec/tui.md`.

## REQ-3256

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The theme MUST be read once, before the sink is built.

The alternative was warning about the absent file too, which lost because almost
nobody has one, so it would warn on every command about a file the user never
wrote (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-056` in `docs/spec/tui.md`, its first obligation.

## REQ-3260

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Prompting MUST go through an `Interaction` trait, separate from rendering.

The alternative was prompting from the printer, which lost because that puts
input and output in one type, which is what made `Confirm` hard to test (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-060` in `docs/spec/tui.md`.

## REQ-3261

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A confirmation MUST send its question to stderr.

`Printer.Confirm` in `v0.1.0` is this behaviour, and it exists because
`fmt.Scanln` failed the command on an empty line (from docs/spec/tui.md, high).
The alternative was reading with a simpler call, which lost because `fmt.Scanln`
failed the command on a bare Enter, which is the advertised default (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-061` in `docs/spec/tui.md`, its first obligation.

## REQ-3262

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

In a non-interactive session, a prompt MUST fail with a message naming what it
wanted, rather than blocking.

A CI run that hangs on a prompt until it times out is the failure to prevent
(from docs/spec/tui.md, high). The alternative was blocking while waiting for
input, which lost because a CI run hangs until it times out (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a
non-interactive default answer is wanted more than a failure (from
docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-062` in `docs/spec/tui.md`.

## REQ-3263

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Interaction` trait MUST also ask a free-text question and return the
answer, because `ctx.prompt` returns a string; see REQ-2826.

The trait has two methods rather than a confirmation built on the free-text one,
because a confirmation has a default and a fixed vocabulary, and the sink that
renders it and the session that cannot answer it both need to know which was
asked (from docs/spec/tui.md, high). The alternative was building the
confirmation on a free-text prompt, which lost because a confirmation has a
default and a fixed vocabulary, and a non-interactive session has to know which
of the two it is refusing (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-063` in `docs/spec/tui.md`, its first obligation.

## REQ-3270

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A write to the output destination that fails MUST NOT panic.

A closed pipe is normal when output is piped into `head` (from docs/spec/tui.md,
high). The alternative was letting the write error propagate, which lost because
`meowctl status | head` would report a broken pipe as a failure (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-070` in `docs/spec/tui.md`, its first obligation.

## REQ-3271

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: static

Adding a variant to `Event` MUST NOT compile until every sink that renders a run
handles it.

It replaces a requirement that asked for an unrecognised event to be rendered as
something rather than dropped (from docs/spec/tui.md, high). Nothing can be
unrecognised: `Event` is not `#[non_exhaustive]` and every sink matches it
exhaustively, so a new variant is a compile error in each one (from
docs/spec/tui.md, high). `ShellSink` is outside this, because it renders one
variant on purpose and is not a rendering of a run (from docs/spec/tui.md,
high). The alternative was asking a sink to render what it does not recognise,
which lost because nothing can be unrecognised: the match is exhaustive, so a
new variant is a compile error, which is stronger (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if `Event` becomes
`#[non_exhaustive]` (from docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-071` in `docs/spec/tui.md`.

## REQ-3280

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every sink MUST be testable against a recorded event stream with no terminal, no
subprocess, and no filesystem.

The alternative was testing through the engine, which lost because every
rendering test would need a run (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-080` in `docs/spec/tui.md`.

## REQ-3281

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Snapshots MUST cover the capability matrix: motion, colour depth, glyph tier,
and width.

`v0.1.0`'s tests check a few cases by hand, which is why the matrix is stated as
an obligation (from docs/spec/tui.md, high). The alternative was spot-checking a
few cells, which lost because that is `v0.1.0`, and the untested cells are where
the degradation bugs are (from docs/design/0.2.0-requirement-tradeoffs.md,
high). Revisit it if the matrix grows enough that the snapshots dominate the
suite (from docs/design/0.2.0-requirement-tradeoffs.md, high).
`docs/design/0.2.0-decisions.md` argues the choice at length (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-081` in `docs/spec/tui.md`.

## REQ-3300

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Every state MUST be legible from its symbol and its wording alone, so losing
colour loses decoration and never information.

The alternative was encoding state in colour, which lost because a pipe,
`NO_COLOR`, or a monochrome terminal would lose information (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-003` in `docs/spec/tui.md`, its second obligation.

## REQ-3301

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A sink MUST NOT change mid-run.

The alternative was re-detecting per event, which lost because output would
change shape mid-run (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-011` in `docs/spec/tui.md`, its second obligation.

## REQ-3302

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ShellSink` MUST write each `ShellLine` verbatim, with no decoration, no indent
and no colour.

`ShellSink` is the exception to rendering every event and is not a rendering of
a run, because whatever it wrote the shell would evaluate; see REQ-3461 and
REQ-1044 (from docs/spec/tui.md, high). The alternative was letting a sink drop
what it cannot show, which lost because a command's output would depend on where
it runs (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-012` in `docs/spec/tui.md`, its second obligation.

## REQ-3303

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ShellSink` MUST write nothing for any event other than `ShellLine`, because
whatever it wrote the shell would evaluate; see REQ-3461 and REQ-1044.

`ShellSink` is the exception to rendering every event and is not a rendering of
a run, because whatever it wrote the shell would evaluate; see REQ-3461 and
REQ-1044 (from docs/spec/tui.md, high). The alternative was letting a sink drop
what it cannot show, which lost because a command's output would depend on where
it runs (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-012` in `docs/spec/tui.md`, its third obligation.

## REQ-3304

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`--format json` on `hook` MUST still produce the event stream, because a program
reading events is not a shell evaluating them.

The alternative was letting `--format json` on `hook` emit shell code, which
lost because a program reading events is not a shell evaluating them, and one of
the two would get the wrong thing (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-013` in `docs/spec/tui.md`, its second obligation.

## REQ-3305

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`LiveSink` MUST erase its region before writing anything permanent, issuing
exactly one cursor-up per drawn line.

`internal/tui/live.go` in `v0.1.0` is the behaviour, including capping the
region to the viewport so the arithmetic cannot exceed it (from
docs/spec/tui.md, high). The alternative was append-only output everywhere,
which lost because the live renderer is the reason progress is readable on a
terminal (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-020` in `docs/spec/tui.md`, its second obligation.

## REQ-3306

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The sink MUST restore the cursor when it is finished with and when it is
dropped, which covers a normal exit and a panic.

A command that exits with a hidden cursor leaves the user's shell broken (from
docs/spec/tui.md, high). A signal arrives at the process rather than at the
sink, so `meowctl-cli` installs the handler and calls the sink; see REQ-3414
(from docs/spec/tui.md, high). The alternative was restoring the cursor on the
normal exit path only, which lost because a Ctrl-C leaves the shell with no
cursor (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-023` in `docs/spec/tui.md`, its second obligation.

## REQ-3307

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The spinner MUST NOT be driven by a timer.

`v0.1.0` animates the spinner from a goroutine, which means a renderer owns a
thread, a mutex and a shutdown path, and a test of the output has to wait for
wall-clock time to pass (from docs/spec/tui.md, high). The cost is real and
bounded: a component whose subprocess runs silently for a minute shows a still
spinner for that minute, and since captured output and every other event redraw
it, the case is a command that produces nothing at all (from docs/spec/tui.md,
high). The alternative was animating from a timer thread, as `v0.1.0` does,
which lost because a renderer that owns a thread owns a mutex and a shutdown
path, and its output cannot be tested without waiting (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a silent
long-running command is common enough to notice (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-026` in `docs/spec/tui.md`, its second obligation.

## REQ-3308

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Colour MUST be downsampled to the depth the terminal reports rather than
assumed.

The alternative was assuming truecolor, which lost because that produces garbage
on a 16-colour terminal (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-042` in `docs/spec/tui.md`, its second obligation.

## REQ-3309

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The ASCII glyph set MUST carry the same distinctions as the Unicode one.

The alternative was always using Unicode, which lost because replacement
characters would appear where the status glyph should be (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-043` in `docs/spec/tui.md`, its second obligation.

## REQ-3310

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unrecognised `MEOWCTL_OUTPUT` value MUST fall back to detection rather than
erroring.

`ParseMode` does this in `v0.1.0`, and failing mid-apply over a typo in an
environment variable is the behaviour to avoid (from docs/spec/tui.md, high).
The alternative was failing on an unrecognised value, which lost because a typo
in an environment variable would fail an apply mid-run (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-044` in `docs/spec/tui.md`, its second obligation.

## REQ-3311

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

Anything other than a `COLORTERM` naming `truecolor` or `24bit` or a `TERM`
containing `256` MUST be the 16-colour depth.

These two variables are how a terminal reports what it takes, which is the
"reports" in REQ-3308 (from docs/spec/tui.md, high). A reader whose theme looks
wrong needs to know which variable to check, and a `COLORTERM` this misreads is
indistinguishable from a palette that is simply ugly (from docs/spec/tui.md,
high). The alternative was leaving "the depth the terminal reports" abstract,
which lost because a reader whose colours look wrong needs to know which
variable to check (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-045` in `docs/spec/tui.md`, its second obligation.

## REQ-3312

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`NO_COLOR` MUST still win over `CLICOLOR_FORCE`.

A caller that renders meowctl's output itself -- a CI log viewer, a pager
invoked deliberately -- has no way to say so otherwise, because from here it
looks exactly like a pipe to a file (from docs/spec/tui.md, high). The
precedence is the convention's: `NO_COLOR` is a user saying they do not want
colour anywhere, and that outranks a caller saying this particular pipe can take
it (from docs/spec/tui.md, high). The alternative was never colouring a pipe,
which lost because a caller rendering the output itself looks exactly like a
pipe to a file from here (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-046` in `docs/spec/tui.md`, its second obligation.

## REQ-3313

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A user MUST be able to point at their own palette.

The alternative was compiling the palette in, which lost because a user whose
terminal clashes with Catppuccin has no recourse (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-050` in `docs/spec/tui.md`, its second obligation.

## REQ-3314

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The theme file MUST be a table per role naming `r`, `g`, `b` and `ansi16`.

The alternative was a file of its own under `$XDG_CONFIG_HOME`, which lost
because a user who moves their configuration between machines expects their
colours to come with it (from docs/design/0.2.0-requirement-tradeoffs.md, high).
The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-053` in `docs/spec/tui.md`, its second obligation.

## REQ-3315

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A role the theme file names MUST be replaced whole.

A partial colour is four numbers with one missing, and guessing which default to
mix in produces a colour nobody chose (from docs/spec/tui.md, high). The
alternative was mixing a named role's missing numbers with the default, which
lost because three numbers and a fourth chosen for you is a colour nobody picked
(from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table
names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-054` in `docs/spec/tui.md`, its second obligation.

## REQ-3316

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A theme read that fails for any reason -- absent, unreadable, malformed -- MUST
leave the default in place.

The alternative was warning about the absent file too, which lost because almost
nobody has one, so it would warn on every command about a file the user never
wrote (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-056` in `docs/spec/tui.md`, its second obligation.

## REQ-3317

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An absent theme file MUST be silent.

Almost nobody has this file, and a warning on every command for a file the user
never wrote is noise (from docs/spec/tui.md, high). The alternative was warning
about the absent file too, which lost because almost nobody has one, so it would
warn on every command about a file the user never wrote (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-056` in `docs/spec/tui.md`, its third obligation.

## REQ-3318

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An unreadable or malformed theme file MUST warn.

Almost nobody has this file, and a warning on every command for a file the user
never wrote is noise (from docs/spec/tui.md, high). The alternative was warning
about the absent file too, which lost because almost nobody has one, so it would
warn on every command about a file the user never wrote (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-056` in `docs/spec/tui.md`, its fourth obligation.

## REQ-3319

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A confirmation MUST treat a bare Enter and end-of-input as no.

`Printer.Confirm` in `v0.1.0` is this behaviour, and it exists because
`fmt.Scanln` failed the command on an empty line (from docs/spec/tui.md, high).
The alternative was reading with a simpler call, which lost because `fmt.Scanln`
failed the command on a bare Enter, which is the advertised default (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-061` in `docs/spec/tui.md`, its second obligation.

## REQ-3320

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A confirmation MUST treat only an explicit yes as yes.

`Printer.Confirm` in `v0.1.0` is this behaviour, and it exists because
`fmt.Scanln` failed the command on an empty line (from docs/spec/tui.md, high).
The alternative was reading with a simpler call, which lost because `fmt.Scanln`
failed the command on a bare Enter, which is the advertised default (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-061` in `docs/spec/tui.md`, its third obligation.

## REQ-3321

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Interaction` trait MUST send a free-text question to stderr for the same
reason a confirmation does.

The trait has two methods rather than a confirmation built on the free-text one,
because a confirmation has a default and a fixed vocabulary, and the sink that
renders it and the session that cannot answer it both need to know which was
asked (from docs/spec/tui.md, high). The alternative was building the
confirmation on a free-text prompt, which lost because a confirmation has a
default and a fixed vocabulary, and a non-interactive session has to know which
of the two it is refusing (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-063` in `docs/spec/tui.md`, its second obligation.

## REQ-3322

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The `Interaction` trait MUST treat end-of-input on a free-text question as an
empty answer, which is what `starPrompt` does.

The trait has two methods rather than a confirmation built on the free-text one,
because a confirmation has a default and a fixed vocabulary, and the sink that
renders it and the session that cannot answer it both need to know which was
asked (from docs/spec/tui.md, high). The alternative was building the
confirmation on a free-text prompt, which lost because a confirmation has a
default and a fixed vocabulary, and a non-interactive session has to know which
of the two it is refusing (from docs/design/0.2.0-requirement-tradeoffs.md,
high). The trade-off table names no condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-063` in `docs/spec/tui.md`, its third obligation.

## REQ-3323

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A write to the output destination that fails MUST NOT abort a run in progress.

A closed pipe is normal when output is piped into `head` (from docs/spec/tui.md,
high). The alternative was letting the write error propagate, which lost because
`meowctl status | head` would report a broken pipe as a failure (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names no
condition that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-TUI-070` in `docs/spec/tui.md`, its second obligation.

## REQ-3340

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The live sink MUST NOT move the cursor while the terminal is narrower than its
minimum width.

A frame laid out wider than the terminal wraps, and the cursor-up arithmetic of
the next frame then redraws over the wrong lines and corrupts the scrollback.

Added during onboarding from the failure-path research; the shipped sink lays
out a terminal narrower than 20 columns at 80 (from
crates/meowctl-tui/src/live.rs:35-39 and live.rs:230-236, high).

## REQ-3341

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A prompt MUST NOT wait for input unless its question was written to a terminal.

The user must see a question before the process waits for its answer, or the run
hangs on a question nobody saw.

Added during onboarding from the failure-path research; the shipped prompt
counts a session as interactive when stdin is a terminal, whatever stderr is
(from crates/meowctl-cli/src/run.rs:257-261 and
crates/meowctl-tui/src/interaction.rs:81-137, high).

## REQ-3342

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

When the terminal reports a zero or unknown width, the live sink MUST keep
laying out at a width it last knew.

A zero width is what a terminal reports in the middle of a resize, and laying a
frame out at zero columns would print nothing useful.

Added during onboarding from the failure-path research; the shipped sink falls
back to the width it read at startup, because `terminal_size` returns nothing
for a zero width (from crates/meowctl-tui/src/caps.rs:143-150, high).

## REQ-3370

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A row the live sink draws MUST NOT exceed the terminal width.

A row that exceeds the width wraps, and a wrapped row breaks the cursor-up
arithmetic the next frame uses to redraw the region, so the width has to be
measured in the columns a terminal renders, where a wide character takes two
(from https://github.com/meowshed/meowctl/pull/71 and
crates/meowctl-tui/src/live.rs:458-466, high).

Added during onboarding from the research on decision 2; the shipped
`display_width` counts characters, so a wide character can push a row past the
width, which BUG-0021 records (from crates/meowctl-tui/src/live.rs:458-466,
high).

## REQ-3372

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-3200
- verification: behavioural

A run that is not a dry run MUST show the components it skips as already
completed as one line with their count, and every other skip on a line of its
own.

A configured machine applies with every component already completed, and a line
for each of them, 150 on one Mac, hides the few lines that say something.
A skip for another reason, another platform or a filter, still names its
component, because a user can act on it; a dry run still lists every skip, as
REQ-3512 requires (ADR-0070).

## REQ-3373

- class: functional
- status: approved
- revised: 2026-12-05
- elaborates: SPC-3200
- verification: behavioural

A phase that runs no component MUST NOT print its heading.

A heading such as `install (0)` with nothing under it says nothing a reader
needs, and three of them end a run in which nothing ran (ADR-0070).

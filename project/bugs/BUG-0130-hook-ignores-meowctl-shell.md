---
id: BUG-0130
artifact: bug
status: approved
severity: major
enters: requirements
found: 2026-12-07
revised: 2026-12-13
---

# `meowctl hook shell` ignores `MEOWCTL_SHELL` and reads only `$SHELL`

Every integration snippet that `meowctl shell <shell>` emits exports
`MEOWCTL_SHELL` before running `meowctl hook shell`, but `hook` ignores it and
derives `ctx.shell` solely from `$SHELL`. Whenever a user runs one shell while
`$SHELL` points at a different login shell, or is empty, `hook shell` emits code
in the wrong shell's syntax and the running shell fails to evaluate it.

## Reproduction

meowctl 0.2.5 at commit `1748f4d`, macOS, with fish and a configuration whose
`shell` hook branches on `ctx.shell` (such as starship or zoxide). Run:

```sh
SHELL=/bin/zsh fish --no-config -c '
set -gx MEOWCTL_SHELL fish
meowctl hook shell
'
```

It happens every time.

## What the system does

`current_shell` in `crates/meowctl-cli/src/run/commands.rs` reads only
`environment.get("SHELL")` and never looks at `MEOWCTL_SHELL`. With
`SHELL=/bin/zsh` and `MEOWCTL_SHELL=fish`, `ctx.shell` is `"zsh"`, so
components emit `eval "$(starship init zsh)"` and `export PATH=...` into fish.
Fish rejects the syntax, and the prompt, `zoxide`, and `direnv` never load.
dotmeow works around this in
`components/fish-config/conf.d/00-environment.fish` by overwriting `SHELL`
before invoking `meowctl shell fish`.

## What it should do, and why

In a runtime hook phase, `ctx.shell` should take the shell name from
`MEOWCTL_SHELL` when it is set and non-empty, and fall back to the base name of
`$SHELL` otherwise. Components branch on `ctx.shell` to choose syntax that the
calling shell will evaluate, and every integration snippet already exports
`MEOWCTL_SHELL` for that shell (`bash`, `zsh`, `fish`, or `posix`).

`v0.1.0` also ignored `MEOWCTL_SHELL` in `internal/cli/hook.go`, and REQ-2802
recorded `$SHELL` as the sole source. Reading `MEOWCTL_SHELL` first breaks no
stored user format under ADR-0002, and keeping `$SHELL` as the fallback
preserves direct `meowctl hook shell` and `meowctl hook login` calls made
without a snippet.

## Triage

REQ-2802 names only `$SHELL`, so this enters at requirements: REQ-2950
supersedes REQ-2802 to prefer `MEOWCTL_SHELL` and fall back to `$SHELL`, and
SPC-2800 states REQ-2950 in its place. It is major because any shell started
with a stale or mismatched `$SHELL`—such as typing `fish` from zsh or restoring
a multiplexer pane—evaluates the wrong syntax and loses its shell integration
silently.

## Closed by

`current_shell` unit tests in `crates/meowctl-cli/src/run/commands.rs` and
`meowctl_shell_takes_precedence_over_login_shell` and
`empty_meowctl_shell_falls_back_to_login_shell` in `tests/hook.rs` verify that
`MEOWCTL_SHELL` takes precedence over `$SHELL`, an empty or absent
`MEOWCTL_SHELL` falls back to the base name of `$SHELL`, and a path in either
variable resolves to its base name [REQ-2950].

---
id: BUG-0120
artifact: bug
status: approved
severity: major
enters: requirements
found: 2026-12-07
revised: 2026-12-07
---

# A shell started from another shell never runs `meowctl hook shell`

The integration snippet exports its run-once guard, `_MEOWCTL_SHELL_DONE`, so
every shell started from a shell that already ran the snippet inherits the
guard and skips `meowctl hook shell`. That shell gets no prompt, no `cd` hook
and no `direnv`.

## Reproduction

meowctl 0.2.5 at commit `1748f4d`, installed through mise, with fish 4.9.3 on
macOS 25.6. The dotmeow 0.3.47 configuration declares components whose `shell`
hook emits `starship init fish | source`. Starting from an environment without
`_MEOWCTL_SHELL_DONE`, run:

```sh
env -u _MEOWCTL_SHELL_DONE SHELL="$(command -v fish)" fish --no-config -c '
meowctl shell fish | source
echo outer: (functions -D fish_prompt)
fish --no-config -c "meowctl shell fish | source; echo inner: (functions -D fish_prompt)"
'
```

It happens every time.

## What the system does

The outer shell gets starship's prompt and the inner one keeps fish's own:

```text
outer: /var/folders/45/.../T//.psub.UeeBiL
inner: embedded:functions/fish_prompt.fish
```

The fish snippet sets the guard with `set -gx _MEOWCTL_SHELL_DONE 1`, and the
bash, zsh and POSIX snippets with `export _MEOWCTL_SHELL_DONE=1`
(`crates/meowctl-cli/src/shell.rs:28,42,54,66`). Either way the guard reaches
the environment of every child process. A user meets this in a terminal
multiplexer started from a shell, in an editor's terminal and in `fish` or
`zsh` typed at a prompt.

## What it should do, and why

Each shell that evaluates the snippet should run `meowctl hook shell` once, so
the hook's prompt, functions and hooks reach that shell. A child process
inherits environment variables, but it doesn't inherit the functions and the
prompt hooks that the hook defines. SPC-3400 says `hook <phase>` is "what a
shell runs on every spawn", but no requirement states it, so the record has a
gap here and `violates` is left out.

`v0.1.0` exports the guard too, because `shell.rs` reproduces `shellSnippets`
byte for byte. The snippet isn't stored in a user's files, though: the shell
evaluates `meowctl shell <shell>` again at every start, so a changed snippet
breaks no file that ADR-0002's parity protects.

## Triage

No requirement covers the behaviour, so this enters at requirements, where a
requirement that every shell evaluating the snippet runs the hook once gets
written. It is major because every nested shell loses everything the `shell`
phase sets up, and nothing reports it. No data is lost.

## Closed by

`a_shell_started_from_a_shell_runs_the_hook_again` in
`crates/meowctl-cli/tests/snippet.rs` evaluates each snippet twice in bash,
zsh, fish and `sh`, then once in a child shell, with a stand-in `meowctl` that
counts the times `hook` runs. Against the exported guard every shell ran the
hook once. The fix keeps the guard, renamed `_MEOWCTL_SHELL_HOOKED`, in the
shell that set it, and every shell now runs the hook twice. The new name also
stops a `_MEOWCTL_SHELL_DONE` that an older meowctl exported from blocking a
shell that starts the new one. [REQ-3600] now states the obligation.

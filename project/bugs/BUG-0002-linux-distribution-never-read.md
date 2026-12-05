---
id: BUG-0002
artifact: bug
status: done
pr: 182
severity: critical
violates: REQ-2341
enters: implement
found: 2026-09-27
revised: 2026-12-05
issue: 138
---

# meowctl never reads the Linux distribution, so every `distros` guard and distribution case fails on Linux

Nothing in the binary reads `/etc/os-release` or detects WSL, so on every Linux
machine `platform().distro`, `distro_like` and `version_id` are empty and `wsl`
is `False`.

## Reproduction

The onboarding research inferred this from the code at `main` as #97 left it and
didn't run it. The probe machine runs macOS, so the research couldn't run it on
Linux. At `main` as #97 left it, from the repository root:

```bash
grep -rn "os-release\|WSL" crates src
```

The search finds no reader. `Platform::current()` fills only `os` and says "the
distribution fields are filled by the caller"
(`crates/meowctl-starlark/src/platform.rs:28-44`). Its only callers,
`crates/meowctl-cli/src/run.rs:273` and `crates/meowctl-module/src/sync.rs:359`,
don't fill them. On a Linux machine, a component declaring
`distros = ["debian"]` then reproduces it: `meowctl apply` drops the component.

## What the system does

`//platform:linux-debian`, `-arch`, `-fedora` and `//platform:wsl` never match
(`platform.rs:60-65`). `Discovered::runs_on` drops every component that declares
`distros = [...]`, because an empty string equals no name
(`crates/meowctl-engine/src/discovery.rs:64-77`). Tests build `Platform` values
by hand (`platform.rs:138-300`,
`crates/meowctl-starlark/tests/evaluation.rs:681`), so none of them sees the
missing detection.

## What it should do, and why

[REQ-2341] says `platform()` reports the `ID`, `ID_LIKE` and `VERSION_ID` values
of `/etc/os-release` on Linux, as `v0.1.0`'s `linuxDistroInfo` does, and
[REQ-2207] and [REQ-3012] depend on it. The fix reads the file and the kernel
release in `meowctl-cli`, the only crate allowed to read the machine, and fills
`Platform` before passing it down.

## Triage

A requirement covers it, so the fix enters at implement. It is critical because
the standard library's package-manager components `apt`, `dnf`, `pacman` and
`apk` scope themselves with `distros=` (history #32), so on Linux every one of
them is dropped and every `pkg()` fails with "no component handles the package
manager" (medium: inferred from #32 and [REQ-3012], not evaluated on Linux).

## Closed by

`this_linux_machine_reports_its_distribution` in `crates/meowctl-cli/src/run.rs`
runs on every Linux test job and fails when `/etc/os-release` gives no `ID`.
`linux_reads_the_distribution_from_os_release` beside it, and the
`os_release` tests in `crates/meowctl-starlark/src/platform.rs`, check the
parsing on any machine.

## Plan

1. `Platform::with_os_release` in `crates/meowctl-starlark/src/platform.rs`
   fills `distro`, `distro_like` and `version_id` from the text of an
   `/etc/os-release`: `ID`, `ID_LIKE` and `VERSION_ID`, with quotes removed and
   `ID` and `ID_LIKE` lower-cased, as `linuxDistroInfo` does. It keeps the
   whole `ID_LIKE` value where `v0.1.0` keeps only its first word, because
   [REQ-2341] asks for the value and [REQ-2208] needs a Mint machine, whose
   `ID_LIKE` is `ubuntu debian`, to match a `debian` case. Tests parse Ubuntu,
   Mint and Fedora files and an empty one.
2. `meowctl-cli` reads `/etc/os-release` through the session's `FileSystem` on
   Linux and passes the filled `Platform` down from `crates/meowctl-cli/src/run.rs`.
   A missing or unreadable file leaves the fields empty [REQ-2342]. A test that
   runs only on Linux fails when `distro` comes back empty on the runner. `wsl`
   stays `false`: no requirement asks for WSL detection, and `v0.1.0` has none.

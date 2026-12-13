//! The integration snippets, evaluated by the shells they are written for.
//!
//! Each test puts a stand-in `meowctl` first on `PATH` that counts the times
//! `hook` runs, then evaluates the snippet in a real shell. A shell that isn't
//! installed is skipped, because CI images carry only some of them.

// `clippy.toml` exempts a function carrying `#[test]`; a helper in a test
// binary is test code by construction.
#![allow(clippy::expect_used)]
// A skipped shell says why on stderr, which is where a test runner shows it;
// a test binary has no live terminal region for the print lint to protect.
#![allow(clippy::print_stderr)]

use std::path::{Path, PathBuf};
use std::process::Command;

use meowctl_cli::Shell;

/// A directory of its own for one shell's run, emptied first.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("meowctl-snippet-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bin")).expect("create the scratch directory");
    dir
}

fn on_path(program: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {program}")])
        .output()
        .is_ok_and(|out| out.status.success())
}

/// Evaluates the snippet twice in one shell, then once in a shell that one
/// starts, and returns how many times `hook` ran.
fn hook_runs(shell: Shell, program: &str, flags: &[&str], script: &str) -> Option<usize> {
    if !on_path(program) {
        eprintln!("skipping: {program} is not on PATH");
        return None;
    }
    let dir = scratch(program);
    let snippet = dir.join("snippet");
    let count = dir.join("count");
    std::fs::write(&snippet, meowctl_cli::shell_snippet(shell)).expect("write the snippet");
    write_stand_in(&dir.join("bin/meowctl"), &count);

    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let status = Command::new(program)
        .args(flags)
        .args(["-c", script])
        .env("PATH", path)
        .env("SNIPPET", &snippet)
        .env_remove("_MEOWCTL_SHELL_HOOKED")
        .env_remove("MEOWCTL_SHELL")
        .env_remove("ENV")
        .env_remove("BASH_ENV")
        .env_remove("ZDOTDIR")
        .status()
        .expect("run the shell");
    assert!(status.success(), "{program} exited with {status}");

    let runs = std::fs::read_to_string(&count)
        .unwrap_or_default()
        .lines()
        .count();
    let _ = std::fs::remove_dir_all(&dir);
    Some(runs)
}

fn write_stand_in(path: &Path, count: &Path) {
    let body = format!(
        "#!/bin/sh\nif [ \"$1\" = hook ]; then echo run >> '{}'; fi\n",
        count.display()
    );
    std::fs::write(path, body).expect("write the stand-in");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
            .expect("make the stand-in executable");
    }
}

/// [REQ-3600] each shell runs the hook once, and a shell it starts runs it
/// again, because the child inherits the environment and not the functions
/// and prompt the hook defines (BUG-0120).
#[test]
fn a_shell_started_from_a_shell_runs_the_hook_again() {
    let cases = [
        (
            Shell::Bash,
            "bash",
            &["--norc", "--noprofile"][..],
            r#". "$SNIPPET"; . "$SNIPPET"; bash --norc --noprofile -c '. "$SNIPPET"'"#,
        ),
        (
            Shell::Zsh,
            "zsh",
            &["-f"][..],
            r#". "$SNIPPET"; . "$SNIPPET"; zsh -f -c '. "$SNIPPET"'"#,
        ),
        (
            Shell::Fish,
            "fish",
            &["--no-config"][..],
            r#"source $SNIPPET; source $SNIPPET; fish --no-config -c 'source $SNIPPET'"#,
        ),
        (
            Shell::Posix,
            "sh",
            &[][..],
            r#". "$SNIPPET"; . "$SNIPPET"; sh -c '. "$SNIPPET"'"#,
        ),
    ];
    for (shell, program, flags, script) in cases {
        let Some(runs) = hook_runs(shell, program, flags, script) else {
            continue;
        };
        assert_eq!(
            runs, 2,
            "{program}: the hook ran {runs} times, where one shell and its child run it once each"
        );
    }
}

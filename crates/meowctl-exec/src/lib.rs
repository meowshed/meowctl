//! Every subprocess meowctl spawns, behind one trait.
//!
//! The trait exists for the same reason [`meowctl_fs::FileSystem`] does: a dry
//! run is an implementation, and a test supplies a scripted one rather than
//! needing `brew` installed.
//!
//! It also owns the hand-off of the terminal to an interactive command. In
//! `v0.1.0` that is `SuspendOutput func() (resume func())`, a callback threaded
//! from the renderer into `ctx.Capabilities` so a Starlark builtin can reach
//! back and stand the renderer down. Here it is two events, and nothing in this
//! crate knows a renderer exists; see [REQ-1622, REQ-1702, REQ-1703, REQ-1704].
//!
//! [`meowctl_fs::FileSystem`]: https://docs.rs/meowctl-fs

mod dry_run;
mod error;
mod real;
mod script;

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use meowctl_common::Event;

pub use dry_run::DryRunExecutor;
pub use error::{ExecError, ExecResult};
pub use real::RealExecutor;
pub use script::{ScriptedExecutor, ScriptedRun};

/// What to run.
///
/// Built from a program and an argument list, never from a shell string, so a
/// component's arguments cannot be reinterpreted by a shell its author did not
/// know was there; see [REQ-1602]. A component that wants shell syntax
/// invokes a shell explicitly, which is visible in the command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The program to run, as written. Resolved on `PATH` by the executor.
    pub program: String,
    /// Its arguments, already split.
    pub args: Vec<String>,
    /// Environment overrides, merged over the parent environment.
    pub env: BTreeMap<String, String>,
    /// The working directory, or the parent's when absent.
    pub cwd: Option<PathBuf>,
    /// Whether the command needs the real terminal.
    ///
    /// An interactive command takes the terminal for its duration, which the
    /// sink is told about through [`Event::TerminalRequested`]. A command that
    /// is not interactive has its output captured and rendered under its
    /// component; see [REQ-1623].
    pub interactive: bool,
}

impl Command {
    /// A command with no arguments, no overrides, and no terminal.
    #[must_use]
    pub fn new(program: impl Into<String>) -> Self {
        Command {
            program: program.into(),
            args: Vec::new(),
            env: BTreeMap::new(),
            cwd: None,
            interactive: false,
        }
    }

    /// Adds arguments.
    #[must_use]
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Sets an environment override.
    #[must_use]
    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }

    /// Sets the working directory.
    #[must_use]
    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }

    /// Marks the command as needing the real terminal.
    #[must_use]
    pub fn interactive(mut self) -> Self {
        self.interactive = true;
        self
    }
}

/// What a command produced.
///
/// The three fields are what `ctx.run` returns in `v0.1.0`, under these names,
/// and component code branches on `exit_code`; see [REQ-1603].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Everything the command wrote to standard output.
    pub stdout: String,
    /// Everything it wrote to standard error.
    pub stderr: String,
    /// Its exit code, or `None` when a signal killed it.
    pub exit_code: Option<i32>,
}

impl Output {
    /// Whether the command exited zero.
    ///
    /// A non-zero exit is a result, not an error: an interrogation hook asking
    /// `brew list` about a package it does not have gets a 1 and wants to read
    /// it; see [REQ-1604].
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.exit_code == Some(0)
    }
}

/// Where an event goes on its way to a sink.
///
/// A function rather than a trait because it has one method and every caller
/// has a closure to hand. The engine passes one that forwards to its stream;
/// a test passes one that collects.
pub type EventSink<'a> = &'a mut dyn FnMut(Event);

/// Running commands.
pub trait Executor: Debug {
    /// Runs a command to completion.
    ///
    /// Emits [`Event::ProcessStarted`], a [`Event::ProcessOutput`] per line,
    /// and [`Event::ProcessFinished`]. An interactive command is wrapped in
    /// [`Event::TerminalRequested`] and [`Event::TerminalReleased`], and the
    /// release is emitted even when the command fails, because a renderer that
    /// never reclaims the terminal leaves the user without a cursor; see
    /// [REQ-1631].
    ///
    /// # Errors
    ///
    /// [`ExecError::NotOnPath`] when the program does not exist, or
    /// [`ExecError::Spawn`] when it could not be started.
    fn run(&self, command: &Command, events: EventSink<'_>) -> ExecResult<Output>;

    /// Resolves a program name on `PATH`.
    ///
    /// Returns `Ok(None)` when nothing matches, because asking whether a tool
    /// is installed is a question rather than an assertion; see [REQ-1632].
    ///
    /// # Errors
    ///
    /// [`ExecError::Spawn`] when `PATH` cannot be read.
    fn which(&self, program: &str) -> ExecResult<Option<PathBuf>>;
}

impl<T: Executor + ?Sized> Executor for std::sync::Arc<T> {
    fn run(&self, command: &Command, events: EventSink<'_>) -> ExecResult<Output> {
        (**self).run(command, events)
    }
    fn which(&self, program: &str) -> ExecResult<Option<PathBuf>> {
        (**self).which(program)
    }
}

/// Splits captured output into the lines a sink renders.
///
/// A trailing newline does not produce an empty last line, because a command
/// that ends its output properly should not look as though it printed a blank.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .filter(|l| !text.is_empty() || !l.is_empty())
}

/// Looks a program up on `PATH`, for implementations that need it.
///
/// A name containing a separator is a path and is used as written. Otherwise
/// each directory on `PATH` is tried, and on Windows each extension in
/// `PATHEXT` as well: an executable there is `cmd.exe`, not `cmd`, so a
/// lookup that only tried the bare name would report every program missing.
/// The directories `add_path` prepended, most recent first.
///
/// Kept here rather than written into the process environment, because
/// `std::env::set_var` is `unsafe` and the workspace denies `unsafe`; the
/// effect on every later run is the same as `starAddPath`'s `os.Setenv`.
static PREPENDED: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Puts a directory first on the `PATH` every later run in this process
/// searches; see [REQ-2825, REQ-2906].
///
/// A directory that is already first is left alone.
pub fn prepend_path(dir: &Path) {
    let Ok(mut prepended) = PREPENDED.lock() else {
        return;
    };
    let first = std::env::split_paths(&joined(&prepended)).next();
    if first.as_deref() != Some(dir) {
        prepended.insert(0, dir.to_path_buf());
    }
}

/// The `PATH` a run searches and hands to its child: the prepended
/// directories, then the process's own.
#[must_use]
pub fn search_path() -> std::ffi::OsString {
    PREPENDED
        .lock()
        .map(|prepended| joined(&prepended))
        .unwrap_or_else(|_| std::env::var_os("PATH").unwrap_or_default())
}

fn joined(prepended: &[PathBuf]) -> std::ffi::OsString {
    let process = std::env::var_os("PATH").unwrap_or_default();
    let entries = prepended
        .iter()
        .cloned()
        .chain(std::env::split_paths(&process));
    std::env::join_paths(entries).unwrap_or(process)
}

pub(crate) fn find_on_path(program: &str) -> Option<PathBuf> {
    if program.contains(std::path::MAIN_SEPARATOR) {
        let path = Path::new(program);
        return path.is_file().then(|| path.to_path_buf());
    }
    let path = search_path();
    std::env::split_paths(&path).find_map(|dir| executable_in(&dir, program))
}

/// The program in this directory, with the platform's extensions tried.
#[cfg(not(windows))]
fn executable_in(dir: &Path, program: &str) -> Option<PathBuf> {
    let candidate = dir.join(program);
    candidate.is_file().then_some(candidate)
}

#[cfg(windows)]
fn executable_in(dir: &Path, program: &str) -> Option<PathBuf> {
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| DEFAULT_PATHEXT.to_owned());
    candidates(program, &pathext)
        .into_iter()
        .map(|name| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// What Windows uses when `PATHEXT` is unset; see [REQ-1606].
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "the rule is Windows's; the test for it is not")
)]
pub(crate) const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The file names a program could have, in the order to try them.
///
/// The bare name first, because a file with no extension is still a file, and
/// then each extension `PATHEXT` names in its own order: a user who put
/// `.PS1` ahead of `.EXE` meant it. Pure, so the order is testable without a
/// Windows machine or a mutated environment; see [REQ-1606].
#[cfg_attr(
    not(windows),
    allow(dead_code, reason = "the rule is Windows's; the test for it is not")
)]
pub(crate) fn candidates(program: &str, pathext: &str) -> Vec<String> {
    let mut names = vec![program.to_owned()];
    names.extend(
        pathext
            .split(';')
            .map(str::trim)
            .filter(|ext| !ext.is_empty())
            .map(|ext| format!("{program}{ext}")),
    );
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [REQ-1606] the bare name first, then each extension in the order
    /// `PATHEXT` names it. A user who put `.PS1` ahead of `.EXE` meant it.
    #[test]
    fn the_extensions_are_tried_in_the_order_pathext_gives() {
        assert_eq!(
            candidates("git", ".PS1;.EXE;.BAT"),
            ["git", "git.PS1", "git.EXE", "git.BAT"]
        );
    }

    /// [REQ-1606] an empty entry is skipped rather than producing the bare
    /// name twice. `PATHEXT` with a trailing `;` is ordinary.
    #[test]
    fn an_empty_entry_is_skipped() {
        assert_eq!(candidates("git", ".EXE;;"), ["git", "git.EXE"]);
        assert_eq!(candidates("git", ""), ["git"]);
    }

    /// [REQ-1606] and space around an entry is not part of the extension.
    #[test]
    fn an_entry_is_trimmed() {
        assert_eq!(
            candidates("git", " .EXE ; .BAT "),
            ["git", "git.EXE", "git.BAT"]
        );
    }

    /// [REQ-1606] the fallback is what Windows itself uses, so a machine
    /// with no `PATHEXT` still finds `git.exe`.
    #[test]
    fn the_default_covers_what_windows_ships() {
        let names = candidates("git", DEFAULT_PATHEXT);
        for expected in ["git.COM", "git.EXE", "git.BAT", "git.CMD"] {
            assert!(names.iter().any(|n| n == expected), "{names:?}");
        }
    }
}

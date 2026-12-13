//! What each command does.
//!
//! Every one of them is the same shape: read what it needs, call into a
//! domain crate, and report. Nothing here decides anything a domain crate
//! could have decided.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use meowctl_common::{ComponentId, Event, Level, Phase, PhaseSet};
use meowctl_config::{HookError, InstalledComponent, InstalledLock, LockFile, Sentinel};
use meowctl_engine::{
    ComponentSource, Declaration, Discovered, Graph, Inputs, Plan, Progress, Runner, Settings,
    Sources, discover, fingerprints, interrupted_run, stale_components,
};
use meowctl_module::{Cache, ModuleLoader, Roots, Upgrade};
use meowctl_starlark::{Evaluator, Loader, NoLoader};

use super::Session;
use crate::cli::{Cli, Command, DepCommand};
use crate::{CliError, CliResult};

/// Runs the parsed command.
pub(super) fn run(cli: &Cli, session: &mut Session<'_>) -> CliResult<()> {
    match &cli.command {
        Command::Version => {
            session.say(crate::version::STRING);
            Ok(())
        }
        Command::Completions { shell } => {
            super::completions(*shell);
            Ok(())
        }
        Command::Shell { shell } => {
            print_to_stdout(crate::shell::snippet(*shell));
            Ok(())
        }
        Command::Check { dir } => check(session, dir),
        Command::Status { all, .. } => status(session, *all),
        Command::Doctor { .. } => doctor(session),
        Command::Dep {
            command: DepCommand::List,
        } => dep_list(session),
        Command::Dep {
            command: DepCommand::Sync { .. },
        } => dep_sync(session, &Upgrade::Nothing),
        Command::Apply {
            components,
            force,
            no_rollback,
            ..
        } => apply(
            session,
            PhaseSet::Install,
            components,
            *force,
            !*no_rollback,
        ),
        Command::Upgrade {
            components,
            force,
            no_rollback,
            ..
        } => apply(
            session,
            PhaseSet::Upgrade,
            components,
            *force,
            !*no_rollback,
        ),
        // `verify` forces, because a check that skipped what it checked last
        // time is not a check. It never rolls back whatever `--no-rollback`
        // says: its one phase is read-only, so there is nothing journalled to
        // undo; see [REQ-1012].
        Command::Verify { components, .. } => {
            apply(session, PhaseSet::Verify, components, true, false)
        }
        Command::Hook { phase } => hook(session, phase),

        Command::Init { repo_url, force } => match repo_url {
            Some(url) => super::writing::bootstrap(session, url, *force),
            None => super::writing::init(session, *force),
        },
        Command::Add {
            components,
            force,
            no_rollback,
            ..
        } => super::writing::add(session, components, *force, !*no_rollback),
        Command::Remove {
            components,
            no_rollback,
            ..
        } => super::writing::remove(session, components, !*no_rollback),
        Command::Dep {
            command:
                DepCommand::Add {
                    name,
                    version,
                    source,
                    local,
                },
        } => super::writing::dep_add(session, name, version.as_deref(), source.as_deref(), *local),
        Command::Dep {
            command: DepCommand::Remove { name, local },
        } => super::writing::dep_remove(session, name, *local),
        Command::Dep {
            command: DepCommand::Upgrade { modules, .. },
        } => {
            let upgrade = if modules.is_empty() {
                Upgrade::Everything
            } else {
                Upgrade::Named(modules.iter().cloned().collect())
            };
            dep_sync(session, &upgrade)
        }
        Command::Dep {
            command: DepCommand::Tidy { .. },
        } => super::writing::dep_tidy(session),
        Command::Update {
            yes, no_rollback, ..
        } => super::writing::update(session, *yes, !*no_rollback),

        // The one command that changes the tool rather than the machine, so
        // it runs alone; see [REQ-3475].
        Command::SelfUpdate => crate::update::self_update(session),
    }
}

impl Session<'_> {
    /// Says something through the sink.
    ///
    /// The only route to standard output there is; see [REQ-3420, REQ-3510].
    pub(crate) fn say(&mut self, text: &str) {
        self.sink.handle(&Event::Message {
            level: Level::Info,
            text: text.to_owned(),
        });
    }

    /// Says something the reader should act on.
    pub(crate) fn warn(&mut self, text: &str) {
        self.sink.handle(&Event::Message {
            level: Level::Warn,
            text: text.to_owned(),
        });
    }

    /// Whether there is a configuration here at all.
    pub(super) fn require_configured(&self) -> CliResult<()> {
        self.layout
            .check(self.fs.as_ref())
            .map_err(|_| CliError::NotConfigured {
                directory: self.layout.root().display().to_string(),
            })
    }

    /// The lock, overlaid with the machine-local one.
    fn lock(&self) -> CliResult<LockFile> {
        let shared = LockFile::read(self.fs.as_ref(), &self.layout.lock())?;
        let local = LockFile::read(self.fs.as_ref(), &self.layout.local_lock())?;
        Ok(shared.overlaid_with(&local))
    }

    /// A loader over the module cache, with the lock's resolutions.
    fn loader<'a>(&'a self, lock: &LockFile) -> ModuleLoader<'a> {
        let mut loader = ModuleLoader::new(
            self.fs.as_ref(),
            self.http.as_ref(),
            Cache::new(self.cache.clone()),
            Roots {
                dotfiles: self.layout.root().to_path_buf(),
                config: self.layout.root().to_path_buf(),
            },
        );
        for (name, entry) in &lock.modules {
            if entry.replaced {
                loader = loader.replacing(name.clone(), entry.path.clone());
                continue;
            }
            let key = if entry.commit_sha.is_empty() {
                entry.version.clone()
            } else {
                entry.commit_sha.clone()
            };
            if !key.is_empty() {
                loader = loader.resolved(name.clone(), key);
            }
        }
        loader
    }
}

/// Where a component's file comes from: the configuration, or a module.
///
/// It holds the pieces it needs rather than the whole session, so a command
/// can still render while discovery is holding one.
struct ConfigSources<'a> {
    declared: Vec<Declaration>,
    loader: &'a dyn Loader,
    components: std::path::PathBuf,
    /// The directories under `components/`, so a component knows whether one
    /// sits beside its file.
    directories: Vec<std::path::PathBuf>,
}

impl Sources for ConfigSources<'_> {
    fn declared(&self) -> Result<Vec<Declaration>, meowctl_engine::EngineError> {
        Ok(self.declared.clone())
    }

    fn source(&self, id: &ComponentId) -> Result<ComponentSource, meowctl_engine::EngineError> {
        if id.is_module_qualified() {
            let file = self.loader.load(id.as_str()).map_err(|e| {
                meowctl_engine::EngineError::Configuration {
                    path: id.as_str().to_owned(),
                    reason: e.to_string(),
                }
            })?;
            // The directory the module file was read from, where its data
            // files ship; see [REQ-2803].
            let directory = file
                .path
                .as_deref()
                .and_then(std::path::Path::parent)
                .map_or_else(
                    || self.components.join(id.logical_name()),
                    std::path::Path::to_path_buf,
                );
            return Ok(ComponentSource {
                text: file.source,
                directory,
            });
        }

        // A bare name is a file in the configuration's own tree, in either of
        // the two layouts in use; see [REQ-3017, REQ-3107].
        let name = id.logical_name();
        let candidates = [
            format!("components/{name}.star"),
            format!("components/{name}/init.star"),
        ];
        for candidate in &candidates {
            if let Ok(file) = self.loader.load(candidate) {
                let beside = self.components.join(name);
                return Ok(ComponentSource {
                    text: file.source,
                    // The directory beside the file when there is one, so
                    // `render_file` finds the data files; otherwise the
                    // components directory itself.
                    directory: if self.directories.contains(&beside) {
                        beside
                    } else {
                        self.components.clone()
                    },
                });
            }
        }
        // Both are named, because a reader who wrote one of them needs to
        // know which spelling was looked for.
        Err(meowctl_engine::EngineError::Configuration {
            path: name.to_owned(),
            reason: format!("no {} and no {}", candidates[0], candidates[1]),
        })
    }
}

/// Reads the components `init.star` and `local.star` declare.
fn declarations(session: &Session<'_>, loader: &dyn Loader) -> CliResult<Vec<Declaration>> {
    let evaluator = Evaluator::new(session.platform.clone(), loader);
    let mut declared: Vec<Declaration> = Vec::new();

    for path in [session.layout.entry(), session.layout.local_entry()] {
        let Ok(bytes) = session.fs.read(&path) else {
            continue;
        };
        let text = String::from_utf8(bytes).map_err(|_| CliError::Configuration {
            message: format!("{} is not UTF-8", path.display()),
            span: None,
        })?;
        let name = path.display().to_string();
        let evaluated = evaluator
            .evaluate(&name, &text)
            .map_err(|e| CliError::Configuration {
                message: format!("{name}: {e}"),
                span: e.span().cloned(),
            })?;
        declared.extend(
            evaluated
                .declarations
                .components
                .iter()
                .map(|decl| Declaration {
                    name: decl.name.clone(),
                    after: decl.after.clone(),
                }),
        );
    }
    Ok(declared)
}

/// Reads the configuration and discovers what it declares.
///
/// The first pass, shared by every command that needs a graph. It evaluates
/// each component file once and registers the package managers, so a hook in
/// the first component can declare a package the last one handles; see
/// [REQ-3020].
fn resolve(session: &Session<'_>, loader: &ModuleLoader<'_>) -> CliResult<Discovered> {
    let declared = declarations(session, loader)?;
    let components = session.layout.components();
    let directories: Vec<std::path::PathBuf> = session
        .fs
        .read_dir(&components)
        .unwrap_or_default()
        .into_iter()
        .filter(|path| {
            matches!(
                session.fs.entry(path),
                Ok(Some(meowctl_fs::Entry::Directory))
            )
        })
        .collect();
    let sources = ConfigSources {
        declared,
        loader,
        components,
        directories,
    };
    Ok(discover(&sources, loader, &session.platform)?)
}

/// The components `local.star` declares, by logical name.
///
/// Which file a component was declared in decides which of the two package
/// locks its packages land in, and nothing else needs to know; see
/// [REQ-1225, REQ-1309].
fn local_declarations(session: &Session<'_>, loader: &dyn Loader) -> CliResult<BTreeSet<String>> {
    let Ok(bytes) = session.fs.read(&session.layout.local_entry()) else {
        return Ok(BTreeSet::new());
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(BTreeSet::new());
    };
    let path = session.layout.local_entry();
    let name = path.display().to_string();
    let evaluated = Evaluator::new(session.platform.clone(), loader)
        .evaluate(&name, &text)
        .map_err(|e| CliError::Configuration {
            message: format!("{name}: {e}"),
            span: e.span().cloned(),
        })?;
    Ok(evaluated
        .declarations
        .components
        .iter()
        .map(|decl| ComponentId::logical_of(&decl.name).to_owned())
        .collect())
}

/// Records what a run declared in `pkgs.lock` and `pkgs.local.lock`.
///
/// Merged into whatever is there rather than replacing it, and a file with
/// nothing new is left alone, which is what `appendPkgsLock` does. `v0.1.0`
/// records the constraint as both the requested and the installed version,
/// because nothing interrogates the manager for what it actually put down;
/// see [REQ-1225, REQ-1309].
fn record_packages(
    session: &mut Session<'_>,
    packages: &BTreeMap<String, Vec<meowctl_starlark::PackageDecl>>,
    local: &BTreeSet<String>,
) -> CliResult<()> {
    if packages.is_empty() {
        return Ok(());
    }

    let mut shared = LockFile::read(session.fs.as_ref(), &session.layout.packages_lock())?;
    let mut owned = LockFile::read(session.fs.as_ref(), &session.layout.local_packages_lock())?;
    let (mut shared_dirty, mut owned_dirty) = (false, false);

    for (component, declarations) in packages {
        let into = if local.contains(component) {
            owned_dirty = true;
            &mut owned
        } else {
            shared_dirty = true;
            &mut shared
        };
        for declaration in declarations {
            into.packages
                .entry(declaration.manager.clone())
                .or_default()
                .insert(
                    declaration.name.clone(),
                    meowctl_config::PackageEntry {
                        requested: declaration.version.clone(),
                        installed: declaration.version.clone(),
                        note: String::new(),
                    },
                );
        }
    }

    if shared_dirty {
        shared.write(session.fs.as_ref(), &session.layout.packages_lock())?;
    }
    if owned_dirty {
        owned.write(session.fs.as_ref(), &session.layout.local_packages_lock())?;
    }
    Ok(())
}

/// Runs a phase set.
pub(super) fn apply(
    session: &mut Session<'_>,
    phase_set: PhaseSet,
    filter: &[String],
    force: bool,
    rollback: bool,
) -> CliResult<()> {
    session.require_configured()?;

    // A journal left behind means the last run stopped partway, and that is
    // worth saying before anything else happens; see [REQ-3042].
    if let Some(records) = interrupted_run(&session.layout.journal()) {
        session.say(&format!(
            "a previous run stopped partway and left {records} operation(s) to undo"
        ));
    }

    let lock = session.lock()?;
    let loader = session.loader(&lock);
    let discovered = resolve(session, &loader)?;
    let graph = Graph::build(&discovered)?;
    let graph = graph.restricted_to(filter)?;

    // A module whose fingerprint moved invalidates every component that came
    // from it, transitive ones included; see [REQ-3043, REQ-3116].
    let installed = InstalledLock::read(session.fs.as_ref(), &session.layout.installed())?;
    let ids: Vec<ComponentId> = graph.components().iter().map(|c| c.id.clone()).collect();
    let current = fingerprints(&ids, &lock);
    let stale = stale_components(&ids, &installed.fingerprints(), &current);

    let sentinel = Sentinel::read(session.fs.as_ref(), &session.layout.state())?;
    let mut progress = Progress::new(sentinel, session.layout.state());
    progress.forget(session.fs.as_ref(), &stale)?;

    let plan = Plan::compute(
        &graph,
        phase_set,
        &Inputs {
            sentinel: Some(progress.sentinel()),
            filter,
            excluded: &discovered.excluded,
            force,
        },
    );

    // A dry run renders the plan and executes nothing, which is what makes
    // the two agree about what work there is; see [REQ-3422, REQ-3512].
    if session.dry_run {
        session.sink.handle(&Event::PlanComputed {
            phase_set: plan.phase_set,
            steps: plan.steps.clone(),
        });
        return Ok(());
    }

    let journal = Arc::new(std::sync::Mutex::new(
        meowctl_ops::Journal::open(session.layout.journal()).map_err(|e| {
            CliError::General(format!("the rollback journal could not be opened: {e}"))
        })?,
    ));
    let effects = meowctl_ctx::Effects {
        fs: Arc::clone(&session.fs),
        exec: Arc::clone(&session.exec),
        http: Arc::clone(&session.http),
        interaction: Arc::clone(&session.interaction),
        journal: Some(Arc::clone(&journal)),
        events: Arc::clone(&session.events),
    };

    let evaluator = Evaluator::new(session.platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        Settings {
            home: session.home.clone(),
            state_root: session.layout.root().join("state"),
            platform: session.platform.clone(),
            environment: session.environment.clone(),
            dry_run: false,
            rollback,
            shell: None,
            interrupted: Arc::clone(&session.interrupted),
        },
    )
    .recording(progress);

    let report = runner.run(&plan);

    // Recorded even when the run failed, because a package installed before
    // the failure is installed; `appendPkgsLock` runs on the same footing.
    let local = local_declarations(session, &loader)?;
    record_packages(session, &report.packages, &local)?;

    if let Some(failure) = report.failure {
        return Err(CliError::General(failure.to_string()));
    }
    // Not a success: the command did not do what was asked, and a script that
    // read an interrupted apply as a finished one would go on to the next
    // step; see [REQ-3454, REQ-3519].
    if report.interrupted {
        return Err(CliError::General(
            "stopped: the run was interrupted, and what it had done is recorded".to_owned(),
        ));
    }
    // The run finished, so nothing in it is left to undo, and a later failed
    // run must not replay it; see [REQ-2025].
    journal
        .lock()
        .map_err(|_| CliError::General("the rollback journal is poisoned".to_owned()))?
        .truncate()
        .map_err(|e| {
            CliError::General(format!("the rollback journal could not be emptied: {e}"))
        })?;
    // What the next run compares against, so an unchanged module is not run
    // again; see [REQ-1230, REQ-3043].
    if phase_set == PhaseSet::Install {
        let declared: Vec<(String, String)> = graph
            .components()
            .iter()
            .filter(|c| c.declared)
            .map(|c| {
                let name = c.logical_name().to_owned();
                let version = current.get(&name).cloned().unwrap_or_default();
                (name, version)
            })
            .collect();
        let records = installed_after(&installed.fingerprints(), &declared, !filter.is_empty());
        InstalledLock::write(session.fs.as_ref(), &session.layout.installed(), &records)?;
    }
    let line = finished_line(phase_set, &report);
    let events = Arc::clone(&session.events);
    emit_last(&events, &mut |event| session.sink.handle(&event), line);
    Ok(())
}

/// What `installed.lock` records after a successful install.
///
/// Every declared component with its current module fingerprint; for a run
/// scoped to some components, the earlier records with those updated, which
/// is `computeNewInstalled`; see [REQ-1230].
fn installed_after(
    previous: &BTreeMap<String, String>,
    declared: &[(String, String)],
    scoped: bool,
) -> Vec<InstalledComponent> {
    let mut records: BTreeMap<String, String> = if scoped {
        previous.clone()
    } else {
        BTreeMap::new()
    };
    for (name, version) in declared {
        records.insert(name.clone(), version.clone());
    }
    records
        .into_iter()
        .map(|(name, version)| InstalledComponent { name, version })
        .collect()
}

/// Sends the line that ends a run through the collected stream.
///
/// The engine's events are collected and rendered after the command returns,
/// so a line said straight to the sink would come first; see [REQ-3592]. The
/// sink takes it only when the stream is poisoned, so the line is never lost.
fn emit_last(
    events: &Arc<std::sync::Mutex<dyn FnMut(Event) + Send>>,
    sink: &mut dyn FnMut(Event),
    text: String,
) {
    let event = Event::Message {
        level: Level::Info,
        text,
    };
    match events.lock() {
        Ok(mut emit) => emit(event),
        Err(_) => sink(event),
    }
}

/// The last line of a run that finished, naming how many components did
/// work; see [REQ-3592].
///
/// A phase in which nothing had work prints only its heading, so without this
/// line a finished run looks like one that stopped.
fn finished_line(phase_set: PhaseSet, report: &meowctl_engine::Report) -> String {
    let worked: BTreeSet<&str> = report
        .finished
        .iter()
        .filter(|(_, _, outcome)| matches!(outcome, meowctl_common::Outcome::Succeeded))
        .map(|(_, component, _)| component.as_str())
        .collect();
    match worked.len() {
        0 => format!("{phase_set}: finished, no component had anything to do"),
        1 => format!("{phase_set}: finished, 1 component did work"),
        n => format!("{phase_set}: finished, {n} components did work"),
    }
}

/// The shell `ctx.shell` reports, preferring `MEOWCTL_SHELL` over `$SHELL`.
///
/// The integration snippets export `MEOWCTL_SHELL` for the shell that will
/// evaluate `hook shell`, whereas `$SHELL` names the login shell and can
/// disagree inside another shell or a multiplexer pane; see [REQ-2950].
fn current_shell(environment: &std::collections::BTreeMap<String, String>) -> Option<String> {
    ["MEOWCTL_SHELL", "SHELL"].into_iter().find_map(|key| {
        let value = environment.get(key)?;
        std::path::Path::new(value)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
    })
}

/// Runs the runtime hooks for a phase and emits what they contributed.
///
/// The command a shell runs on every spawn. Nothing it does reaches the exit
/// code: a shell that cannot start is worse than a shell that starts without
/// its integration, so a failure is recorded in `.hook-error` and the command
/// still succeeds; see [REQ-3462, REQ-3522].
fn hook(session: &mut Session<'_>, phase: &str) -> CliResult<()> {
    // Not every phase name, only the two a shell spawn runs. The rest belong
    // to a phase set and are reached through `apply`; see [REQ-3460, REQ-3520].
    let phase: Phase = match phase.parse() {
        Ok(phase @ (Phase::Shell | Phase::Login)) => phase,
        _ => {
            return Err(CliError::Usage(format!(
                "hook takes {} or {}, not {phase}",
                Phase::Shell,
                Phase::Login
            )));
        }
    };

    match run_hook(session, phase) {
        Ok(()) => {
            HookError::clear(session.fs.as_ref(), &session.layout.hook_error())?;
            Ok(())
        }
        Err(reason) => {
            let flag = HookError {
                at: rfc3339(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs()),
                ),
                reason,
            };
            // The write failing is the one thing left to report, and even
            // that goes to the flag's absence rather than to the shell.
            let _ = flag.write(session.fs.as_ref(), &session.layout.hook_error());
            Ok(())
        }
    }
}

/// Runs one runtime hook phase, reporting why it stopped rather than failing.
///
/// The error is a string because it is written to a file and read by a human,
/// not mapped to an exit code: every path out of `hook` exits zero.
fn run_hook(session: &mut Session<'_>, phase: Phase) -> Result<(), String> {
    let describe = |e: &dyn std::fmt::Display| e.to_string();

    let lock = session.lock().map_err(|e| describe(&e))?;
    let loader = session.loader(&lock);
    let discovered = resolve(session, &loader).map_err(|e| describe(&e))?;
    let graph = Graph::build(&discovered).map_err(|e| describe(&e))?;

    // No journal: a `shell` hook that writes is misusing the phase, and a
    // rollback on a shell spawn would undo the previous one; see
    // [REQ-3465, REQ-3526].
    let effects = meowctl_ctx::Effects {
        fs: Arc::clone(&session.fs),
        exec: Arc::clone(&session.exec),
        http: Arc::clone(&session.http),
        interaction: Arc::clone(&session.interaction),
        journal: None,
        events: Arc::clone(&session.events),
    };

    let evaluator = Evaluator::new(session.platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        Settings {
            home: session.home.clone(),
            state_root: session.layout.root().join("state"),
            platform: session.platform.clone(),
            environment: session.environment.clone(),
            dry_run: false,
            rollback: false,
            shell: current_shell(&session.environment),
            interrupted: Arc::clone(&session.interrupted),
        },
    );

    match runner.run_hook(phase).failure {
        None => Ok(()),
        Some(failure) => Err(failure.to_string()),
    }
}

/// Lists what the manifests declare.
///
/// A directory with no configuration gets an empty list rather than a
/// refusal: "nothing is declared" is an answer to the question; see
/// [REQ-3450, REQ-3515, REQ-3516].
fn dep_list(session: &mut Session<'_>) -> CliResult<()> {
    let lock = session.lock()?;
    for (name, entry) in &lock.modules {
        let what = if entry.replaced {
            format!("replaced by {}", entry.path)
        } else if entry.commit_sha.is_empty() {
            entry.version.clone()
        } else {
            entry.commit_sha.clone()
        };
        session.say(&format!("{name} {what}"));
    }
    Ok(())
}

/// The components a file declares, by name.
pub(super) fn parse_components(
    session: &Session<'_>,
    name: &str,
    source: &str,
) -> CliResult<Vec<String>> {
    let loader = NoLoader;
    let evaluated = Evaluator::new(session.platform.clone(), &loader)
        .evaluate(name, source)
        .map_err(|e| CliError::Configuration {
            message: format!("{name}: {e}"),
            span: e.span().cloned(),
        })?;
    Ok(evaluated
        .declarations
        .components
        .iter()
        .map(|decl| decl.name.clone())
        .collect())
}

/// Reads a manifest by evaluating it.
///
/// One evaluator reads every manifest meowctl encounters, so `deps.mod` and a
/// module's `MODULE.meow` cannot drift apart; see [REQ-2206, REQ-2303].
pub(super) fn parse_modfile(
    session: &Session<'_>,
    name: &str,
    source: &str,
) -> CliResult<meowctl_config::Modfile> {
    let loader = NoLoader;
    let evaluated = Evaluator::new(session.platform.clone(), &loader)
        .evaluate(name, source)
        .map_err(|e| CliError::Configuration {
            message: format!("{name}: {e}"),
            span: e.span().cloned(),
        })?;

    let modfile = meowctl_config::Modfile {
        module: evaluated
            .declarations
            .module
            .as_ref()
            .map(|decl| meowctl_config::Module {
                name: decl.name.clone(),
                version: decl.version.clone(),
            }),
        deps: evaluated
            .declarations
            .deps
            .iter()
            .map(|dep| meowctl_config::Dep {
                name: dep.name.clone(),
                version: dep.version.clone(),
                source: dep.source.clone(),
            })
            .collect(),
        replaces: evaluated
            .declarations
            .replaces
            .iter()
            .map(|replace| meowctl_config::Replace {
                name: replace.name.clone(),
                path: replace.path.clone(),
                source: replace.source.clone(),
            })
            .collect(),
    };
    // A manifest naming both of an entry's two fields leaves the resolver
    // choosing between two answers; see [REQ-1212, REQ-1303].
    modfile.check(std::path::Path::new(name))?;
    Ok(modfile)
}

/// Resolves the manifests into their locks.
///
/// Each manifest gets its own lock, and a module in both resolves in each:
/// a machine-local override must not land in the committed lock; see
/// [REQ-2452, REQ-2513].
pub(super) fn dep_sync(session: &mut Session<'_>, upgrade: &Upgrade) -> CliResult<()> {
    session.require_configured()?;

    let shared_replaces = manifest_of(session, &session.layout.modfile())?.replaces;
    let local_replaces = manifest_of(session, &session.layout.local_modfile())?.replaces;
    // A machine-local override wins wherever both name a module, which is
    // what the local file is for; see [REQ-2422].
    let replaces = meowctl_module::overlay_replaces(&shared_replaces, &local_replaces);

    let syncer = meowctl_module::Syncer::new(
        session.fs.as_ref(),
        session.http.as_ref(),
        Cache::new(session.cache.clone()),
        crate::version::STRING,
        now(),
    );

    let mut resolved: Vec<(std::path::PathBuf, meowctl_module::Synced)> = Vec::new();
    for (manifest, lock) in [
        (session.layout.modfile(), session.layout.lock()),
        (session.layout.local_modfile(), session.layout.local_lock()),
    ] {
        if !session.fs.exists(&manifest).unwrap_or(false) {
            continue;
        }
        let declared = manifest_of(session, &manifest)?;
        if declared.deps.is_empty() {
            continue;
        }
        let previous = LockFile::read(session.fs.as_ref(), &lock)?;
        let synced = syncer.sync(&declared.deps, &replaces, &previous, upgrade)?;
        resolved.push((lock, synced));
    }

    for (lock, synced) in resolved {
        for (name, version) in &synced.resolved {
            session.say(&format!("{name} {version}"));
        }
        if session.dry_run {
            continue;
        }
        synced.lock.write(session.fs.as_ref(), &lock)?;
    }
    Ok(())
}

/// Reads a manifest, treating an absent one as empty.
fn manifest_of(
    session: &Session<'_>,
    path: &std::path::Path,
) -> CliResult<meowctl_config::Modfile> {
    let Ok(bytes) = session.fs.read(path) else {
        return Ok(meowctl_config::Modfile::default());
    };
    let text = String::from_utf8(bytes).map_err(|_| CliError::Configuration {
        message: format!("{} is not UTF-8", path.display()),
        span: None,
    })?;
    parse_modfile(session, &path.display().to_string(), &text)
}

/// The time a lock records as its own.
///
/// Read once here rather than inside the resolver, because a component that
/// asks the clock cannot be tested; see [REQ-1222].
fn now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or_else(|_| "unknown".to_owned(), |d| rfc3339(d.as_secs()))
}

/// Seconds since the epoch, as an RFC 3339 timestamp in UTC.
///
/// Written out rather than pulled in: one format, one call site, and a date
/// library would be a dependency for twenty lines of arithmetic.
fn rfc3339(seconds: u64) -> String {
    const DAYS_IN_MONTH: [u64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let (mut days, rest) = (seconds / 86_400, seconds % 86_400);
    let (hour, minute, second) = (rest / 3600, (rest % 3600) / 60, rest % 60);

    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if days < length {
            break;
        }
        days -= length;
        year += 1;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let mut month = 1;
    for (index, length) in DAYS_IN_MONTH.iter().enumerate() {
        let length = if index == 1 && leap { 29 } else { *length };
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!(
        "{year:04}-{month:02}-{:02}T{hour:02}:{minute:02}:{second:02}Z",
        days + 1
    )
}

/// Reports what the last run did.
///
/// A directory with no configuration gets "no runs recorded" rather than a
/// refusal, for the reason [REQ-3450, REQ-3515, REQ-3516] gives.
fn status(session: &mut Session<'_>, all: bool) -> CliResult<()> {
    // A shell whose integration is missing is what the user came to ask
    // about, so it is said before the run metadata rather than after it; see
    // [REQ-3464, REQ-3523, REQ-3524, REQ-3525].
    if HookError::present(session.fs.as_ref(), &session.layout.hook_error()) {
        session.warn("the last runtime hook failed -- run 'meowctl doctor' for the reason");
    }

    let sentinel = Sentinel::read(session.fs.as_ref(), &session.layout.state())?;

    if sentinel.last_run.phase_set.is_empty() && sentinel.completed_components.is_empty() {
        session.say("no runs recorded");
        return Ok(());
    }

    let started = sentinel
        .last_run
        .started_at
        .map_or_else(|| "never".to_owned(), |when| when.to_string());
    session.say(&format!(
        "last run: {} started {started}, {}",
        sentinel.last_run.phase_set,
        if sentinel.last_run.completed {
            "completed"
        } else {
            "did not complete"
        }
    ));

    // The ten most recent, newest first, with `--all` for the rest: the
    // ledger is append-only and on a real configuration it is 579 lines, which
    // buries the metadata the command exists to report.
    let shown: Vec<&meowctl_config::CompletedComponent> = if all {
        sentinel.completed_components.iter().rev().collect()
    } else {
        sentinel
            .completed_components
            .iter()
            .rev()
            .take(10)
            .collect()
    };
    for record in shown {
        session.say(&format!("{} {}", record.phase, record.component));
    }
    if !all && sentinel.completed_components.len() > 10 {
        let rest = sentinel.completed_components.len() - 10;
        session.say(&format!("{rest} more; --all shows them"));
    }
    Ok(())
}

/// Reports what is wrong with the configuration and the environment.
fn doctor(session: &mut Session<'_>) -> CliResult<()> {
    let root = session.layout.root().to_path_buf();
    let configured = session.layout.check(session.fs.as_ref()).is_ok();
    session.say(&format!("config directory: {}", root.display()));
    session.say(&format!(
        "entry point: {}",
        if configured { "found" } else { "missing" }
    ));

    let modfile_there = session
        .fs
        .exists(&session.layout.modfile())
        .unwrap_or(false);
    session.say(&format!(
        "deps.mod: {}",
        if modfile_there { "found" } else { "missing" }
    ));
    let lock_there = session.fs.exists(&session.layout.lock()).unwrap_or(false);
    session.say(&format!(
        "deps.lock: {}",
        if lock_there { "found" } else { "missing" }
    ));
    session.say(&format!("module cache: {}", session.cache.display()));
    session.say(&format!("platform: {}", session.platform.os));

    // `doctor` is where the reason lives, because `status` is piped and a
    // traceback would bury what it reports; see [REQ-3464, REQ-3523, REQ-3524, REQ-3525].
    if let Some(flag) = HookError::read(session.fs.as_ref(), &session.layout.hook_error()) {
        session.warn(&format!(
            "runtime hook failed at {}: {}",
            flag.at, flag.reason
        ));
    }
    Ok(())
}

/// Walks a directory and evaluates every component file in it.
fn check(session: &mut Session<'_>, dir: &std::path::Path) -> CliResult<()> {
    let loader = NoLoader;
    let evaluator = Evaluator::new(session.platform.clone(), &loader);
    let mut checked = 0usize;
    let mut problems: Vec<String> = Vec::new();

    // A directory that is not there is a mistake in the argument, not a tree
    // with no components in it.
    // A general failure rather than a configuration one: the directory is an
    // argument to this command, not part of anybody's configuration, and
    // `v0.1.0` exits 1 for it.
    if !session.fs.exists(dir).unwrap_or(false) {
        return Err(CliError::General(format!("{} is not there", dir.display())));
    }

    // Recursively, because components are laid out as `<dir>/<name>/init.star`
    // and a flat walk validates nothing; the `fix(check)` commit is why.
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        let Ok(entries) = session.fs.read_dir(&current) else {
            continue;
        };
        for entry in entries {
            let name = entry
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            // A dotted directory cannot contribute a component, and walking
            // `.git` finds files nobody meant to check.
            if name.starts_with('.') {
                continue;
            }
            if matches!(
                session.fs.entry(&entry),
                Ok(Some(meowctl_fs::Entry::Directory))
            ) {
                pending.push(entry);
                continue;
            }
            if !name.ends_with(".star") {
                continue;
            }
            checked += 1;
            let Ok(bytes) = session.fs.read(&entry) else {
                continue;
            };
            let Ok(text) = String::from_utf8(bytes) else {
                problems.push(format!("{}: not UTF-8", entry.display()));
                continue;
            };
            if let Err(e) = evaluator.evaluate(&entry.display().to_string(), &text) {
                problems.push(format!("{}: {e}", entry.display()));
            }
        }
    }

    session.say(&format!(
        "checked {checked} file(s), {} problem(s)",
        problems.len()
    ));
    for problem in &problems {
        session.sink.handle(&Event::Message {
            level: Level::Error,
            text: problem.clone(),
        });
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(CliError::Configuration {
            message: format!("{} component file(s) did not evaluate", problems.len()),
            span: None,
        })
    }
}

/// Writes to standard output directly.
///
/// The one command whose standard output another program reads, so the text
/// is written verbatim rather than rendered; see [REQ-3421, REQ-3511].
fn print_to_stdout(text: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|(name, version)| ((*name).to_owned(), (*version).to_owned()))
            .collect()
    }

    fn recorded(installed: &[InstalledComponent]) -> Vec<(String, String)> {
        let mut all: Vec<(String, String)> = installed
            .iter()
            .map(|c| (c.name.clone(), c.version.clone()))
            .collect();
        all.sort();
        all
    }

    /// [REQ-1230] an apply of the whole configuration records every declared
    /// component at its current fingerprint, and drops what it no longer
    /// declares (BUG-0110).
    #[test]
    fn a_whole_apply_records_every_declared_component() {
        let previous: BTreeMap<String, String> = pairs(&[("@dotmeow", "0.3.32"), ("gone", "1")])
            .into_iter()
            .collect();
        let declared = pairs(&[("@dotmeow", "0.3.44"), ("blender", "0.2.24"), ("xcode", "")]);
        assert_eq!(
            recorded(&installed_after(&previous, &declared, false)),
            pairs(&[("@dotmeow", "0.3.44"), ("blender", "0.2.24"), ("xcode", "")])
        );
    }

    /// [REQ-1230] a scoped apply updates what it ran and keeps the rest.
    #[test]
    fn a_scoped_apply_keeps_the_other_records() {
        let previous: BTreeMap<String, String> =
            pairs(&[("@dotmeow", "0.3.32"), ("blender", "0.2.17")])
                .into_iter()
                .collect();
        let declared = pairs(&[("blender", "0.2.24")]);
        assert_eq!(
            recorded(&installed_after(&previous, &declared, true)),
            pairs(&[("@dotmeow", "0.3.32"), ("blender", "0.2.24")])
        );
    }

    /// [REQ-3592] the finished line joins the collected stream after the run's
    /// own events, so it renders last (BUG-0100).
    #[test]
    fn the_finished_line_follows_the_runs_events() {
        let held: Arc<std::sync::Mutex<Vec<Event>>> = Arc::default();
        let into = Arc::clone(&held);
        let events: Arc<std::sync::Mutex<dyn FnMut(Event) + Send>> =
            Arc::new(std::sync::Mutex::new(move |event| {
                if let Ok(mut all) = into.lock() {
                    all.push(event);
                }
            }));
        if let Ok(mut emit) = events.lock() {
            emit(Event::Message {
                level: Level::Info,
                text: "the run".to_owned(),
            });
        }
        let mut direct = Vec::new();
        emit_last(
            &events,
            &mut |event| direct.push(event),
            "finished".to_owned(),
        );

        assert!(
            direct.is_empty(),
            "nothing reaches the sink ahead of the run"
        );
        let texts: Vec<String> = held
            .lock()
            .expect("the stream")
            .iter()
            .filter_map(|event| match event {
                Event::Message { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(texts, ["the run", "finished"]);
    }

    /// [REQ-3592] a finished run says so, counting each component once and
    /// only when a hook of it did work.
    #[test]
    fn a_finished_run_counts_the_components_that_did_work() {
        let id = |name: &str| name.parse::<ComponentId>().expect("an id");
        let report = meowctl_engine::Report {
            finished: vec![
                (
                    Phase::Install,
                    id("git"),
                    meowctl_common::Outcome::Succeeded,
                ),
                (
                    Phase::Install,
                    id("fish"),
                    meowctl_common::Outcome::NothingToDo,
                ),
                (
                    Phase::Install,
                    id("zsh"),
                    meowctl_common::Outcome::Succeeded,
                ),
                (
                    Phase::InstallConfigure,
                    id("git"),
                    meowctl_common::Outcome::Succeeded,
                ),
                (
                    Phase::InstallConfigure,
                    id("fish"),
                    meowctl_common::Outcome::NothingToDo,
                ),
            ],
            ..meowctl_engine::Report::default()
        };
        assert_eq!(
            finished_line(PhaseSet::Install, &report),
            "install: finished, 2 components did work"
        );

        let idle = meowctl_engine::Report::default();
        assert_eq!(
            finished_line(PhaseSet::Install, &idle),
            "install: finished, no component had anything to do"
        );
    }

    /// A loader that serves one module file from one place on disk.
    use meowctl_starlark::LoadedFile;

    struct OneFile(std::path::PathBuf);

    impl Loader for OneFile {
        fn load(&self, module: &str) -> meowctl_starlark::StarlarkResult<LoadedFile> {
            Ok(LoadedFile {
                name: module.to_owned(),
                source: "component(\"git-config\")\n".to_owned(),
                path: Some(self.0.clone()),
            })
        }
    }

    /// [REQ-2803] a module component's `component_dir` is the directory its
    /// file was read from, not one in the configuration, because its data
    /// files ship beside it in the module.
    #[test]
    fn a_module_component_lives_where_its_file_was_read() {
        let cached = std::path::PathBuf::from("/cache/dotmeow/0.3.32/components/git-config");
        let loader = OneFile(cached.join("init.star"));
        let sources = ConfigSources {
            declared: Vec::new(),
            loader: &loader,
            components: std::path::PathBuf::from("/config/components"),
            directories: Vec::new(),
        };
        let id: ComponentId = "@dotmeow//components/git-config"
            .parse()
            .expect("a module id");
        let source = sources.source(&id).expect("the source");
        assert_eq!(source.directory, cached);
    }

    /// [REQ-1222] the timestamp a lock and a sentinel record.
    ///
    /// Twenty lines of arithmetic written out rather than a date dependency,
    /// which means the arithmetic is ours to hold. Every case is a known
    /// second-since-the-epoch and the string `date -u -r <n>` prints for it.
    #[test]
    fn a_timestamp_is_the_date_that_second_falls_on() {
        for (seconds, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (1, "1970-01-01T00:00:01Z"),
            (59, "1970-01-01T00:00:59Z"),
            (60, "1970-01-01T00:01:00Z"),
            (3_599, "1970-01-01T00:59:59Z"),
            (3_600, "1970-01-01T01:00:00Z"),
            (86_399, "1970-01-01T23:59:59Z"),
            (86_400, "1970-01-02T00:00:00Z"),
            // The end of January, which is where a month length is wrong.
            (2_678_399, "1970-01-31T23:59:59Z"),
            (2_678_400, "1970-02-01T00:00:00Z"),
            // 1970 is not a leap year: 28 February is followed by 1 March.
            (5_011_200, "1970-02-28T00:00:00Z"),
            (5_097_600, "1970-03-01T00:00:00Z"),
            // 1972 is, so it has a 29 February between the two.
            (68_083_200, "1972-02-28T00:00:00Z"),
            (68_169_600, "1972-02-29T00:00:00Z"),
            (68_256_000, "1972-03-01T00:00:00Z"),
            // 2000 is a leap year despite being a century, which is the
            // whole of the `% 400` rule.
            (951_696_000, "2000-02-28T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_800, "2000-03-01T00:00:00Z"),
            // 2100 is a century that is not, which is the `% 100` rule.
            (4_107_456_000, "2100-02-28T00:00:00Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
            // The end of a year, and the start of the next.
            (31_535_999, "1970-12-31T23:59:59Z"),
            (31_536_000, "1971-01-01T00:00:00Z"),
            // A date somebody might actually see in a lock file.
            (1_790_000_000, "2026-09-21T14:13:20Z"),
        ] {
            assert_eq!(rfc3339(seconds), expected, "{seconds}");
        }
    }

    /// [REQ-1222] every month has the length it has, checked by walking a
    /// whole non-leap year one day at a time.
    ///
    /// A single wrong length shifts every date after it, and a test naming
    /// two dates would catch only the months between them.
    #[test]
    fn every_month_of_a_year_has_its_own_length() {
        const LENGTHS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        // 1971-01-01, a year that is not a leap year.
        let mut seconds = 31_536_000u64;

        for (index, length) in LENGTHS.iter().enumerate() {
            let month = u32::try_from(index).expect("twelve fits") + 1;
            for day in 1..=*length {
                assert_eq!(
                    rfc3339(seconds),
                    format!("1971-{month:02}-{day:02}T00:00:00Z"),
                    "{seconds}"
                );
                seconds += 86_400;
            }
        }
        assert_eq!(rfc3339(seconds), "1972-01-01T00:00:00Z");
    }

    /// [REQ-1222] and the clock that reads it produces one of those, so a
    /// lock written now round-trips as a TOML datetime.
    #[test]
    fn the_clock_produces_a_timestamp_of_that_shape() {
        let written = now();
        assert_eq!(written.len(), 20, "{written}");
        assert!(written.ends_with('Z'), "{written}");
        // The shape a TOML datetime has, which is what the sentinel stores.
        assert_eq!(&written[4..5], "-", "{written}");
        assert_eq!(&written[10..11], "T", "{written}");
        assert_eq!(&written[13..14], ":", "{written}");
        assert!(
            written[..4].chars().all(|c| c.is_ascii_digit()),
            "{written}"
        );
    }

    /// [REQ-2950] `MEOWCTL_SHELL` wins over `$SHELL`, and an absent or empty
    /// `MEOWCTL_SHELL` falls back to the base name of `$SHELL` (BUG-0130).
    #[test]
    fn current_shell_prefers_meowctl_shell_and_falls_back_to_login_shell() {
        let env = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect()
        };

        assert_eq!(
            current_shell(&env(&[("MEOWCTL_SHELL", "fish"), ("SHELL", "/bin/zsh")])),
            Some("fish".to_owned())
        );
        assert_eq!(
            current_shell(&env(&[
                ("MEOWCTL_SHELL", "/opt/homebrew/bin/fish"),
                ("SHELL", "/bin/zsh"),
            ])),
            Some("fish".to_owned())
        );
        assert_eq!(
            current_shell(&env(&[("MEOWCTL_SHELL", "posix")])),
            Some("posix".to_owned())
        );
        assert_eq!(
            current_shell(&env(&[("MEOWCTL_SHELL", ""), ("SHELL", "/bin/zsh")])),
            Some("zsh".to_owned())
        );
        assert_eq!(
            current_shell(&env(&[("SHELL", "/bin/zsh")])),
            Some("zsh".to_owned())
        );
        assert_eq!(current_shell(&env(&[("SHELL", "")])), None);
        assert_eq!(current_shell(&env(&[])), None);
    }
}

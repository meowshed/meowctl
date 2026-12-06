//! Running a plan, against an in-memory world.
//!
//! [REQ-3001] is held by the shape of this file rather than by a case in
//! it: every test walks `discover` to `Graph::build` to `Plan::compute` to
//! `Runner::run`, in that order, because each takes what the one before
//! returned. A stage cannot be entered with what an earlier one has not
//! produced, and there is no test to write for that -- the alternative does
//! not compile.
//!
//! Everything here runs real Starlark hooks against a `MemFs` and a scripted
//! executor, which is what the effects-behind-traits design buys: a test of
//! the runner needs no machine to run on.

// `clippy.toml` exempts a function carrying `#[test]`; a helper in a test
// binary is test code by construction.
#![allow(clippy::expect_used)]

mod support;

use meowctl_common::{Event, Outcome, Phase, PhaseSet};
use meowctl_engine::{Declaration, Graph, Inputs, Plan, Runner, discover};
use meowctl_exec::ScriptedRun;
use meowctl_starlark::Evaluator;
use support::{Config, NoLoads, macos, settings, world};

/// A component whose install hook writes a file.
fn writes(name: &str, path: &str) -> String {
    format!("component({name:?})\ndef install(ctx):\n    ctx.write_file({path:?}, \"x\")\n")
}

/// A component whose install hook fails.
fn fails(name: &str) -> String {
    format!("component({name:?})\ndef install(ctx):\n    fail(\"no\")\n")
}

/// Runs a configuration and returns the report and the world it ran against.
fn run(
    config: &Config,
    runs: Vec<ScriptedRun>,
    rollback: bool,
    journal: Option<std::path::PathBuf>,
) -> (meowctl_engine::Report, support::World) {
    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");
    let plan = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());

    let (effects, world) = world(runs, journal);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        settings(&platform, rollback),
    );
    (runner.run(&plan), world)
}

/// [REQ-3050] the stream a sink renders: a plan, then a phase around its
/// components, and a start and a finish around each.
#[test]
fn the_run_emits_the_events_a_sink_renders() {
    let config = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));
    let (report, world) = run(&config, Vec::new(), false, None);
    assert!(report.succeeded(), "{report:?}");

    let kinds: Vec<&str> = world
        .seen()
        .iter()
        .map(|event| match event {
            Event::PlanComputed { .. } => "plan",
            Event::PhaseStarted { .. } => "phase-started",
            Event::PhaseFinished { .. } => "phase-finished",
            Event::ComponentStarted { .. } => "component-started",
            Event::ComponentFinished { .. } => "component-finished",
            Event::OpApplied { .. } => "op",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds[0], "plan");
    assert!(
        kinds.contains(&"component-started") && kinds.contains(&"component-finished"),
        "{kinds:?}"
    );
    assert_eq!(
        kinds.iter().filter(|k| **k == "phase-started").count(),
        3,
        "one per phase in the install set: {kinds:?}"
    );
}

/// [REQ-3033, REQ-3111] an absent hook is a success with nothing to do, not a skip:
/// most components define three of the thirteen phases.
#[test]
fn a_component_with_no_hook_for_the_phase_has_nothing_to_do() {
    let config = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));
    let (_, world) = run(&config, Vec::new(), false, None);

    let outcomes: Vec<Outcome> = world.finished().into_iter().map(|(_, o)| o).collect();
    assert_eq!(
        outcomes,
        [
            Outcome::NothingToDo,
            Outcome::Succeeded,
            Outcome::NothingToDo
        ],
        "install_check and install_configure are absent; install ran"
    );
}

/// [REQ-3030, REQ-3108] a phase stops at the first component that fails. Running on
/// would produce a cascade of errors about tools that never installed.
#[test]
fn a_phase_stops_at_the_first_component_that_fails() {
    let config = Config::new()
        .declaring(Declaration::new("first"), &fails("first"))
        .declaring(Declaration::new("second"), &writes("second", "~/second"));

    let (report, world) = run(&config, Vec::new(), false, None);
    let failure = report.failure.expect("it failed");
    assert_eq!(failure.component.as_str(), "first");

    assert!(
        !world.fs.paths().iter().any(|p| p.ends_with("second")),
        "the second component never ran: {:?}",
        world.fs.paths()
    );
}

/// [REQ-3060] and the failure names the component, the phase, and what
/// went wrong.
#[test]
fn a_failure_names_the_component_the_phase_and_the_error() {
    let config = Config::new().declaring(Declaration::new("broken"), &fails("broken"));
    let (report, _) = run(&config, Vec::new(), false, None);

    let failure = report.failure.expect("it failed");
    let message = failure.to_string();
    assert!(message.contains("broken"), "{message}");
    assert!(message.contains("install"), "{message}");
    assert!(message.contains("no"), "{message}");
}

/// [REQ-3031, REQ-3109] a phase set stops at the first failed phase, so a component
/// is not configured after its install failed.
#[test]
fn a_phase_set_stops_at_the_first_failed_phase() {
    let config = Config::new().declaring(
        Declaration::new("zsh"),
        "component(\"zsh\")\ndef install(ctx):\n    fail(\"no\")\ndef install_configure(ctx):\n    ctx.write_file(\"~/configured\", \"x\")\n",
    );
    let (report, world) = run(&config, Vec::new(), false, None);

    assert!(report.failure.is_some());
    assert!(
        !world.fs.paths().iter().any(|p| p.ends_with("configured")),
        "install_configure never ran: {:?}",
        world.fs.paths()
    );
}

/// [REQ-3063] a component that fails does not stop the run reporting the
/// ones that already succeeded.
#[test]
fn the_components_that_succeeded_are_still_reported() {
    let config = Config::new()
        .declaring(Declaration::new("first"), &writes("first", "~/first"))
        .declaring(
            Declaration::new("second").after(&["first"]),
            &fails("second"),
        );

    let (report, _) = run(&config, Vec::new(), false, None);
    let succeeded: Vec<&str> = report
        .finished
        .iter()
        .filter(|(_, _, outcome)| *outcome == Outcome::Succeeded)
        .map(|(_, id, _)| id.as_str())
        .collect();
    assert_eq!(succeeded, ["first"]);
    assert!(report.failure.is_some());
}

/// [REQ-3032, REQ-3110] and [REQ-3061, REQ-3120]: a failed run undoes what it did, and
/// says how that went -- the outcome and how many inverses applied, so a user
/// who has to finish by hand knows where the run left them.
#[test]
fn a_failed_run_rolls_back_what_it_did() {
    let temp = tempfile::tempdir().expect("a temporary directory");
    let config = Config::new()
        .declaring(Declaration::new("first"), &writes("first", "~/first"))
        .declaring(
            Declaration::new("second").after(&["first"]),
            &fails("second"),
        );

    let (report, world) = run(
        &config,
        Vec::new(),
        true,
        Some(temp.path().join("journal.ndjson")),
    );

    assert!(report.failure.is_some());
    let rolled_back = report.rolled_back.expect("a rollback ran");
    assert_eq!(rolled_back.outcome, meowctl_ops::Outcome::Ok);
    assert!(rolled_back.applied >= 1, "{rolled_back:?}");
    assert!(
        !world.fs.paths().iter().any(|p| p.ends_with("first")),
        "the write was undone: {:?}",
        world.fs.paths()
    );
}

/// [REQ-3032, REQ-3110] and a caller that turned rollback off keeps what the run
/// did, which is what `--no-rollback` is for.
#[test]
fn rollback_can_be_turned_off() {
    let temp = tempfile::tempdir().expect("a temporary directory");
    let config = Config::new()
        .declaring(Declaration::new("first"), &writes("first", "~/first"))
        .declaring(
            Declaration::new("second").after(&["first"]),
            &fails("second"),
        );

    let (report, world) = run(
        &config,
        Vec::new(),
        false,
        Some(temp.path().join("journal.ndjson")),
    );
    assert!(report.rolled_back.is_none());
    assert!(
        world.fs.paths().iter().any(|p| p.ends_with("first")),
        "what it did is still there: {:?}",
        world.fs.paths()
    );
}

/// [REQ-2615, REQ-2703] and [REQ-2610]: a package a hook declares reaches the handler
/// for its manager, with the arguments the declaration carried.
#[test]
fn a_package_a_hook_declares_reaches_its_handler() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    ctx.run("brew", ["install", name])
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef install(ctx):\n    pkg(\"brew\", \"git\")\n",
        );

    let (report, world) = run(
        &config,
        vec![ScriptedRun::ok("brew install git", "")],
        false,
        None,
    );
    assert!(report.succeeded(), "{report:?}");
    assert_eq!(world.exec.ran(), ["brew install git"]);
}

/// [REQ-2706] a package a hook declares is installed before `pkg()` returns,
/// so the hook can use it on the next line, as `v0.1.0` allows (BUG-0050).
#[test]
fn a_hook_can_use_a_package_it_just_declared() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    ctx.write_file(ctx.home + "/installed-" + name, "x")
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let tools = r#"
component("tools")
def install(ctx):
    pkg("brew", "git")
    if not ctx.file_exists(ctx.home + "/installed-git"):
        fail("git is not installed yet")
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(Declaration::new("tools").after(&["homebrew"]), tools);

    let (report, _) = run(&config, Vec::new(), false, None);
    assert!(report.succeeded(), "{report:?}");
}

/// [REQ-2706] a hook's declaration runs where the hook makes it, between the
/// commands before and after it.
#[test]
fn a_hook_declaration_runs_where_the_hook_makes_it() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    ctx.run("brew", ["install", name])
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let tools = r#"
component("tools")
def install(ctx):
    ctx.run("before", [])
    pkg("brew", "inner")
    ctx.run("after", [])
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(Declaration::new("tools").after(&["homebrew"]), tools);

    let (report, world) = run(
        &config,
        vec![
            ScriptedRun::ok("before", ""),
            ScriptedRun::ok("brew install inner", ""),
            ScriptedRun::ok("after", ""),
        ],
        false,
        None,
    );
    assert!(report.succeeded(), "{report:?}");
    assert_eq!(world.exec.ran(), ["before", "brew install inner", "after"]);
}

/// [REQ-2708] a repository a hook adds is added before `repo()` returns, so
/// the hook can install from it on the next line (BUG-0080).
#[test]
fn a_hook_can_install_from_a_repository_it_just_added() {
    let handler = r#"
pm_name = "dnf"
component("dnf")
def add_repo(ctx, **kwargs):
    ctx.run("dnf", ["copr", "enable", kwargs["copr"]])
def install_pkg(ctx, name, version, **kwargs):
    ctx.run("dnf", ["install", name])
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let tools = r#"
component("tools")
def install(ctx):
    repo(manager = "dnf", copr = "jdxcode/mise")
    pkg(manager = "dnf", name = "mise")
"#;
    let config = Config::new()
        .declaring(Declaration::new("dnf"), handler)
        .declaring(Declaration::new("tools").after(&["dnf"]), tools);

    let (report, world) = run(
        &config,
        vec![
            ScriptedRun::ok("dnf copr enable jdxcode/mise", ""),
            ScriptedRun::ok("dnf install mise", ""),
        ],
        false,
        None,
    );
    assert!(report.succeeded(), "{report:?}");
    assert_eq!(
        world.exec.ran(),
        ["dnf copr enable jdxcode/mise", "dnf install mise"]
    );
}

/// [REQ-2710] a package a file declares at its top level installs once, in
/// `install`, and not again in `install_configure` (BUG-0090).
#[test]
fn a_top_level_package_installs_once() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    ctx.run("brew", ["install", name])
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let tools = r#"
component("tools")
pkg("brew", "top")
def install(ctx):
    pass
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(Declaration::new("tools").after(&["homebrew"]), tools);

    let (report, world) = run(
        &config,
        vec![ScriptedRun::ok("brew install top", "")],
        false,
        None,
    );
    assert!(report.succeeded(), "{report:?}");
    assert_eq!(world.exec.ran(), ["brew install top"]);
}

/// [REQ-2630] a package naming a manager nothing handles fails the component
/// that declared it, and says what is registered.
#[test]
fn a_package_with_no_handler_fails_the_component_that_declared_it() {
    let config = Config::new().declaring(
        Declaration::new("tools"),
        "component(\"tools\")\ndef install(ctx):\n    pkg(\"bwer\", \"git\")\n",
    );

    let (report, _) = run(&config, Vec::new(), false, None);
    let failure = report.failure.expect("it failed");
    assert_eq!(failure.component.as_str(), "tools");
    assert!(failure.reason.contains("bwer"), "{}", failure.reason);
}

/// [REQ-2631, REQ-2704] a handler that raises fails the component that declared the
/// package, and the message names both files.
#[test]
fn a_handler_that_raises_names_both_components() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    fail("brew: command not found")
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef install(ctx):\n    pkg(\"brew\", \"git\")\n",
        );

    let (report, _) = run(&config, Vec::new(), false, None);
    let failure = report.failure.expect("it failed");
    assert_eq!(failure.component.as_str(), "tools", "not the handler");
    assert!(failure.reason.contains("homebrew"), "{}", failure.reason);
    assert!(failure.reason.contains("tools"), "{}", failure.reason);
    assert!(failure.reason.contains("git"), "{}", failure.reason);
}

/// [REQ-2612] a handler with no `update_pkg` installs `latest` instead, which
/// is what most handlers rely on.
#[test]
fn updating_without_update_pkg_installs_latest() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    ctx.run("brew", ["install", name, version])
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return []
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef update(ctx):\n    uppkg(\"brew\", \"git\")\n",
        );

    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(&config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");
    let plan = Plan::compute(&graph, PhaseSet::Update, &Inputs::default());

    let (effects, world) = world(vec![ScriptedRun::ok("brew install git latest", "")], None);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        settings(&platform, false),
    );
    let report = runner.run(&plan);

    assert!(report.succeeded(), "{report:?}");
    assert_eq!(world.exec.ran(), ["brew install git latest"]);
}

/// [REQ-3051, REQ-3117, REQ-3118] the engine holds no renderer: everything a run says goes
/// out as an event. A test that reads only events sees the whole run.
#[test]
fn nothing_the_run_says_bypasses_the_event_stream() {
    let config = Config::new().declaring(
        Declaration::new("zsh"),
        "component(\"zsh\")\ndef install(ctx):\n    ctx.log(\"configuring\")\n",
    );
    let (_, world) = run(&config, Vec::new(), false, None);

    assert!(
        world
            .seen()
            .iter()
            .any(|e| matches!(e, Event::Message { text, .. } if text == "configuring")),
        "even a hook's own words are an event"
    );
}

/// [REQ-2620] `query_pm` reaches the handler for its manager and returns what
/// `interrogate` returned, which is a list of package names.
#[test]
fn query_pm_returns_what_the_handler_reports() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    pass
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    result = ctx.run("brew", ["list"])
    return [line for line in result.stdout.split("\n") if line]
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef install(ctx):\n    for name in query_pm(\"brew\"):\n        ctx.write_file(\"~/\" + name, \"x\")\n",
        );

    let (report, world) = run(
        &config,
        vec![ScriptedRun::ok("brew list", "git\njq\n")],
        false,
        None,
    );
    assert!(report.succeeded(), "{report:?}");

    let written: Vec<String> = world
        .fs
        .paths()
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| n == "git" || n == "jq")
        .collect();
    assert_eq!(written, ["git", "jq"], "{:?}", world.fs.paths());
}

/// [REQ-2620] `interrogate` runs with the asking component's `ctx`, not the
/// handler's, so a handler reading `ctx.component_dir` sees the caller's.
#[test]
fn interrogate_runs_with_the_asking_components_ctx() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    pass
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return [ctx.component_dir]
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef install(ctx):\n    for d in query_pm(\"brew\"):\n        ctx.log(d)\n",
        );

    let (report, world) = run(&config, Vec::new(), false, None);
    assert!(report.succeeded(), "{report:?}");
    assert!(
        world.seen().iter().any(|e| matches!(
            e,
            Event::Message { text, .. } if text.ends_with("tools")
        )),
        "the caller's component_dir, not the handler's: {:?}",
        world.seen()
    );
}

/// [REQ-2632] a handler returning the wrong shape is reported as the
/// handler's defect rather than coerced.
#[test]
fn an_interrogate_that_returns_the_wrong_shape_is_reported() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    pass
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    return "git"
"#;
    let config = Config::new()
        .declaring(Declaration::new("homebrew"), handler)
        .declaring(
            Declaration::new("tools").after(&["homebrew"]),
            "component(\"tools\")\ndef install(ctx):\n    query_pm(\"brew\")\n",
        );

    let (report, _) = run(&config, Vec::new(), false, None);
    let failure = report.failure.expect("it failed");
    assert!(
        failure.reason.contains("list of strings"),
        "{}",
        failure.reason
    );
}

/// [REQ-2621] and [REQ-1611, REQ-1700]: during a dry run whether a command runs
/// depends on the phase, and `interrogate` called from a read-only one still
/// gets its answer. A plan that could not ask what is installed would be
/// built on nothing.
#[test]
fn interrogate_runs_its_command_in_a_read_only_phase_of_a_dry_run() {
    let handler = r#"
pm_name = "brew"
component("homebrew")
def install_pkg(ctx, name, version, **kwargs):
    pass
def uninstall_pkg(ctx, name, version, **kwargs):
    pass
def interrogate(ctx):
    result = ctx.run("brew", ["list"])
    return [line for line in result.stdout.split("\n") if line]
"#;
    let asking = |phase: &str| {
        format!(
            "component(\"tools\")\ndef {phase}(ctx):\n    ctx.log(str(len(query_pm(\"brew\"))))\n"
        )
    };

    for (phase, expected) in [("install_check", "1"), ("install", "0")] {
        let config = Config::new()
            .declaring(Declaration::new("homebrew"), handler)
            .declaring(
                Declaration::new("tools").after(&["homebrew"]),
                &asking(phase),
            );

        let loader = NoLoads;
        let platform = macos();
        let discovered = discover(&config, &loader, &platform).expect("discovery");
        let graph = Graph::build(&discovered).expect("the graph builds");
        let plan = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());

        let (effects, world) = world(vec![ScriptedRun::ok("brew list", "git\n")], None);
        let evaluator = Evaluator::new(platform.clone(), &loader);
        let mut runner = Runner::new(
            &graph,
            &discovered.registry,
            evaluator,
            effects,
            meowctl_engine::Settings {
                dry_run: true,
                ..settings(&platform, false)
            },
        );
        let report = runner.run(&plan);

        assert!(report.succeeded(), "{phase}: {report:?}");
        assert!(
            world
                .seen()
                .iter()
                .any(|e| matches!(e, Event::Message { text, .. } if text == expected)),
            "{phase}: expected {expected}, saw {:?}",
            world.seen()
        );
    }
}

/// A component whose shell hook emits a line.
fn emits(name: &str, line: &str) -> String {
    format!("component({name:?})\ndef shell(ctx):\n    ctx.emit({line:?})\n")
}

/// Runs one runtime hook phase and returns the report and the world.
fn run_hook(config: &Config, phase: Phase) -> (meowctl_engine::Report, support::World) {
    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");

    let (effects, world) = world(Vec::new(), None);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        settings(&platform, false),
    );
    (runner.run_hook(phase), world)
}

/// [REQ-3035, REQ-3112, REQ-3113, REQ-3114, REQ-3115] every component runs, every time. `shell` runs on every
/// shell spawn, so skipping one because it ran last time would mean a shell
/// without its integration.
#[test]
fn a_runtime_hook_runs_every_component() {
    let config = Config::new()
        .declaring(Declaration::new("zsh"), &emits("zsh", "export A=1"))
        .declaring(Declaration::new("fish"), &emits("fish", "set -gx B 2"));

    let (report, world) = run_hook(&config, Phase::Shell);
    assert!(report.succeeded(), "{report:?}");

    let lines: Vec<String> = world
        .seen()
        .iter()
        .filter_map(|event| match event {
            Event::ShellLine { line } => Some(line.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(lines, ["export A=1", "set -gx B 2"]);
}

/// [REQ-3035, REQ-3112, REQ-3113, REQ-3114, REQ-3115] no plan is announced and no phase is framed, so a sink
/// writing shell code sees shell code and nothing else; see [REQ-3461, REQ-3521].
#[test]
fn a_runtime_hook_emits_only_what_a_hook_produced() {
    let config = Config::new().declaring(Declaration::new("zsh"), &emits("zsh", "export A=1"));
    let (_, world) = run_hook(&config, Phase::Shell);

    for event in world.seen() {
        assert!(
            !matches!(
                event,
                Event::PlanComputed { .. }
                    | Event::PhaseStarted { .. }
                    | Event::PhaseFinished { .. }
                    | Event::ComponentStarted { .. }
                    | Event::ComponentFinished { .. }
            ),
            "a runtime hook framed its run: {event:?}"
        );
    }
}

/// [REQ-3035, REQ-3112, REQ-3113, REQ-3114, REQ-3115] a component that fails stops the run and is reported, so
/// the caller can record why the shell has no integration.
#[test]
fn a_failing_runtime_hook_stops_and_says_which_component() {
    let config = Config::new()
        .declaring(
            Declaration::new("zsh"),
            "component(\"zsh\")\ndef shell(ctx):\n    fail(\"no\")\n",
        )
        .declaring(Declaration::new("fish"), &emits("fish", "set -gx B 2"));

    let (report, world) = run_hook(&config, Phase::Shell);
    let failure = report.failure.expect("the run failed");
    assert_eq!(failure.component.as_str(), "zsh");
    assert_eq!(failure.phase, Phase::Shell);

    assert!(
        !world
            .seen()
            .iter()
            .any(|e| matches!(e, Event::ShellLine { .. })),
        "the run stopped at the first failure"
    );
}

/// [REQ-3062, REQ-3121] a run the user has stopped does not start another
/// component.
#[test]
fn an_interrupted_run_starts_no_further_component() {
    let config = Config::new()
        .declaring(Declaration::new("first"), &writes("first", "~/a"))
        .declaring(Declaration::new("second"), &writes("second", "~/b"));

    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(&config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");
    let plan = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());

    let (effects, world) = world(Vec::new(), None);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        support::interrupted_settings(&platform),
    );

    let report = runner.run(&plan);
    assert!(report.interrupted, "{report:?}");
    assert!(
        report.finished.is_empty(),
        "a stopped run ran a component: {:?}",
        report.finished
    );
    assert!(
        !world
            .seen()
            .iter()
            .any(|e| matches!(e, Event::ComponentStarted { .. })),
        "a stopped run started a component"
    );
}

/// [REQ-3064] and it keeps its journal, because the next run reports it
/// and undoing work the user stopped is not what stopping asked for.
#[test]
fn an_interrupted_run_does_not_roll_back() {
    let config = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));

    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(&config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");
    let plan = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());

    let (effects, _world) = world(Vec::new(), None);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        support::interrupted_settings(&platform),
    );

    let report = runner.run(&plan);
    assert!(report.interrupted);
    assert!(
        report.rolled_back.is_none(),
        "a stopped run rolled back: {:?}",
        report.rolled_back
    );
}

/// [REQ-3062, REQ-3121] a run nobody stopped is unaffected, which is the case that
/// would break if the flag were read the wrong way round.
#[test]
fn a_run_nobody_stopped_finishes() {
    let config = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));
    let (report, _) = run(&config, Vec::new(), false, None);

    assert!(!report.interrupted, "{report:?}");
    assert!(report.succeeded(), "{report:?}");
}

/// [REQ-3041] a component that failed is not recorded as done.
///
/// Recording it would make the next run skip the thing that broke, which is
/// the one component it must not skip.
#[test]
fn a_failed_component_is_not_recorded_as_completed() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let state = dir.path().join("state.toml");

    let config = Config::new()
        .declaring(Declaration::new("good"), &writes("good", "~/a"))
        .declaring(Declaration::new("bad").after(&["good"]), &fails("bad"));

    let loader = NoLoads;
    let platform = macos();
    let discovered = discover(&config, &loader, &platform).expect("discovery");
    let graph = Graph::build(&discovered).expect("the graph builds");
    let plan = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());

    let (effects, _world) = world(Vec::new(), None);
    let fs = std::sync::Arc::clone(&effects.fs);
    let evaluator = Evaluator::new(platform.clone(), &loader);
    let mut runner = Runner::new(
        &graph,
        &discovered.registry,
        evaluator,
        effects,
        settings(&platform, false),
    )
    .recording(meowctl_engine::Progress::new(
        meowctl_config::Sentinel::default(),
        state.clone(),
    ));

    let report = runner.run(&plan);
    assert!(report.failure.is_some(), "{report:?}");

    let progress = runner.progress().expect("it was recording");
    assert!(
        progress.sentinel().is_completed("install", "good"),
        "the component that worked was not recorded"
    );
    assert!(
        !progress.sentinel().is_completed("install", "bad"),
        "the component that failed was recorded as done"
    );
    let _ = fs;
}

/// [REQ-3003, REQ-3101, REQ-3102] a plan with nothing running says so, and one with something
/// running does not. It is what lets a command say "nothing to do" instead of
/// drawing an empty phase.
#[test]
fn a_plan_knows_whether_it_has_anything_to_do() {
    let config = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));
    let graph = support::graph_of(&config, &macos()).expect("the graph builds");

    let doing = Plan::compute(&graph, PhaseSet::Install, &Inputs::default());
    assert!(!doing.is_empty(), "a plan with a component is not empty");

    let mut sentinel = meowctl_config::Sentinel::default();
    for phase in PhaseSet::Install.phases() {
        sentinel.record(phase.as_str(), "zsh", None);
    }
    let done = Plan::compute(
        &graph,
        PhaseSet::Install,
        &Inputs {
            sentinel: Some(&sentinel),
            ..Inputs::default()
        },
    );
    assert!(done.is_empty(), "everything recorded is nothing to do");
}

/// [REQ-3030, REQ-3108] a report says whether the run succeeded, which is what the
/// exit code is built from.
#[test]
fn a_report_says_whether_the_run_succeeded() {
    let working = Config::new().declaring(Declaration::new("zsh"), &writes("zsh", "~/.zshrc"));
    let (report, _) = run(&working, Vec::new(), false, None);
    assert!(report.succeeded(), "{report:?}");

    let broken = Config::new().declaring(Declaration::new("zsh"), &fails("zsh"));
    let (report, _) = run(&broken, Vec::new(), false, None);
    assert!(!report.succeeded(), "{report:?}");
}

/// [REQ-2610] a package's version reaches the handler, because
/// `install_pkg(ctx, name, version)` is what a handler is written against and
/// a package installed without its constraint is the wrong package.
#[test]
fn a_packages_version_reaches_its_handler() {
    let config = Config::new()
        .declaring(
            Declaration::new("fakepm"),
            concat!(
                "component(\"fakepm\")\n",
                "pm_name = \"fake\"\n",
                "def install_pkg(ctx, name, version):\n",
                "    if version != \"14.1.0\":\n",
                "        fail(\"the version arrived as \" + str(version))\n",
                "    ctx.write_file(ctx.home + \"/installed-\" + name, version)\n",
                "def uninstall_pkg(ctx, name):\n",
                "    pass\n",
                "def interrogate(ctx):\n",
                "    return {}\n",
            ),
        )
        .declaring(
            Declaration::new("tool").after(&["fakepm"]),
            concat!(
                "component(\"tool\")\n",
                "pkg(\"fake\", \"ripgrep\", \"14.1.0\")\n",
                "def install(ctx):\n",
                "    pass\n",
            ),
        );

    let (report, world) = run(&config, Vec::new(), false, None);
    assert!(report.succeeded(), "{report:?}");
    use meowctl_fs::FileSystem as _;
    assert_eq!(
        world
            .fs
            .read(std::path::Path::new(&format!(
                "{}/installed-ripgrep",
                support::HOME
            )))
            .expect("the handler wrote it"),
        b"14.1.0"
    );
}

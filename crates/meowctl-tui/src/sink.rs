//! Where events go.
//!
//! Three sinks over one stream. `PlainSink` writes one line per event and
//! moves no cursor; `JsonSink` writes one object per line and no decoration at
//! all. The live renderer arrives with issue 26.

use std::io::Write;

use meowctl_common::{Event, Level, Outcome, SkipReason};

use crate::theme::{Role, Theme};

/// Something that renders events.
///
/// A sink renders every event it is given. One that silently dropped a variant
/// would make a command's output depend on where it ran; see [REQ-3212, REQ-3302, REQ-3303].
pub trait Sink {
    /// Renders one event.
    ///
    /// A write that fails is not propagated: a closed pipe is normal when
    /// output goes into `head`, and a run must not abort for it; see
    /// [REQ-3270, REQ-3323].
    fn handle(&mut self, event: &Event);

    /// Flushes anything held back.
    fn finish(&mut self) {}
}

/// One line per event, no cursor movement.
///
/// What a pipe, a CI log, a dumb terminal, and `MEOWCTL_OUTPUT=plain` all get.
pub struct PlainSink {
    out: Box<dyn Write>,
    theme: Theme,
    /// Whether anything has been written under the current component, so
    /// captured output knows whether it is the first line.
    in_component: bool,
    /// Whether the plan's already-completed skips are counted rather than
    /// listed, which a run that is not a dry run asks for; see [REQ-3372].
    summarise_completed: bool,
}

impl std::fmt::Debug for PlainSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlainSink")
            .field("theme", &self.theme)
            .finish_non_exhaustive()
    }
}

impl PlainSink {
    /// A sink writing to `out`.
    #[must_use]
    pub fn new(out: Box<dyn Write>, theme: Theme) -> Self {
        PlainSink {
            out,
            theme,
            in_component: false,
            summarise_completed: false,
        }
    }

    /// Shows the plan's already-completed skips as one count line, for a run
    /// that is not a dry run; see [REQ-3372].
    #[must_use]
    pub fn summarising_completed(mut self) -> Self {
        self.summarise_completed = true;
        self
    }

    /// Writes a line, ignoring a failure.
    fn line(&mut self, text: &str) {
        let _ = writeln!(self.out, "{text}");
    }

    /// A line at column zero: the command talking about itself.
    fn heading(&mut self, text: &str) {
        let painted = self.theme.paint(Role::Accent, text);
        self.line(&painted);
    }

    /// A line at one indent: one item.
    fn item(&mut self, role: Role, text: &str) {
        let symbol = self.theme.paint(role, self.theme.symbol(role));
        self.line(&format!("  {symbol} {text}"));
    }
}

impl Sink for PlainSink {
    fn handle(&mut self, event: &Event) {
        match event {
            Event::PlanComputed { phase_set, steps } => {
                // One line per component rather than one per phase and
                // component: a configuration with a hundred components and a
                // three-phase set would otherwise print three hundred lines
                // to say what a hundred say.
                let planned = by_component(steps);
                let running = planned.iter().filter(|(_, skip)| skip.is_none()).count();
                self.heading(&format!(
                    "{phase_set}: {running} of {} component(s)",
                    planned.len()
                ));
                let mut completed = 0;
                for (component, skipped) in planned {
                    if self.summarise_completed
                        && matches!(skipped, Some(SkipReason::AlreadyCompleted))
                    {
                        completed += 1;
                        continue;
                    }
                    match skipped {
                        // Every skip says why: a count alone is not something
                        // a user can act on; see [REQ-3052].
                        Some(reason) => {
                            let separator = self.theme.symbols().separator;
                            self.item(
                                Role::Muted,
                                &format!("{component} {separator} {}", describe(&reason)),
                            );
                        }
                        None => self.item(Role::Success, &component.to_string()),
                    }
                }
                // The count still says why, and a completed component is
                // nothing a user can act on; see [REQ-3372].
                if completed > 0 {
                    self.item(Role::Muted, &format!("{completed} already done"));
                }
            }

            // A phase that runs nothing has nothing under its heading; see
            // [REQ-3373].
            Event::PhaseStarted { phase, total } => {
                if *total > 0 {
                    self.heading(&format!("{phase} ({total})"));
                }
            }

            Event::PhaseFinished { phase, failed } => {
                if *failed > 0 {
                    self.item(Role::Failure, &format!("{phase}: {failed} failed"));
                }
            }

            Event::ComponentStarted { component, .. } => {
                self.in_component = true;
                self.item(Role::Info, &component.to_string());
            }

            Event::ComponentSkipped {
                component, reason, ..
            } => {
                let separator = self.theme.symbols().separator;
                self.item(
                    Role::Muted,
                    &format!("{component} {separator} {}", describe(reason)),
                );
            }

            Event::ComponentFinished {
                component, outcome, ..
            } => {
                self.in_component = false;
                match outcome {
                    Outcome::Succeeded => self.item(Role::Success, &component.to_string()),
                    // Nothing to do is a success with nothing to say, so it
                    // says nothing; see [REQ-3033, REQ-3111].
                    Outcome::NothingToDo => {}
                    Outcome::Failed { error } => {
                        self.item(Role::Failure, &format!("{component}: {error}"));
                    }
                }
            }

            Event::OpApplied { kind, target } => {
                let text = self
                    .theme
                    .paint(Role::Muted, &format!("      {kind} {target}"));
                self.line(&text);
            }

            Event::ProcessStarted { program, args } => {
                let text = self.theme.paint(
                    Role::Muted,
                    &format!("      $ {program} {}", args.join(" ")),
                );
                self.line(&text);
            }

            // Captured output sits under its item and dimmed, which is the
            // second level of indent and the last one; see [REQ-3202].
            Event::ProcessOutput { line, .. } => {
                let text = self.theme.paint(Role::Muted, &format!("      {line}"));
                self.line(&text);
            }

            Event::ProcessFinished { exit_code } => {
                if !matches!(exit_code, Some(0)) {
                    let code = exit_code.map_or_else(|| "a signal".to_owned(), |c| c.to_string());
                    self.item(Role::Warning, &format!("exited {code}"));
                }
            }

            // Nothing to stand down from: this sink owns no region.
            Event::TerminalRequested | Event::TerminalReleased => {}

            Event::Diagnostic {
                level,
                message,
                span,
            } => {
                let role = role_of(*level);
                match span {
                    Some(span) => {
                        self.item(role, &format!("{span}: {message}"));
                        if let Some(source) = &span.source_line {
                            let text = self.theme.paint(Role::Muted, &format!("      {source}"));
                            self.line(&text);
                        }
                    }
                    None => self.item(role, message),
                }
            }

            // Shell code goes to the shell, not to a transcript. `meowctl
            // shell` writes it to stdout itself; a sink rendering a run puts
            // it where a reader can see what a component contributed; see
            // [REQ-1044].
            Event::ShellLine { line } => {
                let text = self.theme.paint(Role::Muted, &format!("      {line}"));
                self.line(&text);
            }

            Event::PathPrepended { directory } => {
                let text = self
                    .theme
                    .paint(Role::Muted, &format!("      PATH += {directory}"));
                self.line(&text);
            }

            Event::Message { level, text } => match level {
                // Verbose detail is held back rather than shown, because a
                // plain log that says everything says nothing.
                Level::Debug => {}
                level => self.item(role_of(*level), text),
            },
        }
    }

    fn finish(&mut self) {
        let _ = self.out.flush();
    }
}

/// One JSON object per event, one per line.
///
/// The interface another program reads. `doctor --json` stops being a
/// hand-written special case and every command gains a machine-readable form;
/// see [REQ-3230] and [REQ-3232].
pub struct JsonSink {
    out: Box<dyn Write>,
}

impl std::fmt::Debug for JsonSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonSink").finish_non_exhaustive()
    }
}

impl JsonSink {
    /// A sink writing to `out`.
    #[must_use]
    pub fn new(out: Box<dyn Write>) -> Self {
        JsonSink { out }
    }
}

impl Sink for JsonSink {
    fn handle(&mut self, event: &Event) {
        // No colour, no glyph, no padding: a consumer that had to strip
        // terminal decoration would be parsing a rendering; see [REQ-3231].
        let Ok(line) = serde_json::to_string(event) else {
            return;
        };
        let _ = writeln!(self.out, "{line}");
    }

    fn finish(&mut self) {
        let _ = self.out.flush();
    }
}

/// What a shell evaluates.
///
/// Not a rendering of a run. `meowctl hook shell` runs on every shell spawn
/// and its stdout is passed to `eval`, so a glyph, an indent or a colour code
/// would be evaluated as shell code. Every event but [`Event::ShellLine`] is
/// dropped for the same reason; see [REQ-3212, REQ-3302, REQ-3303] and [REQ-3461, REQ-3521].
pub struct ShellSink {
    out: Box<dyn Write>,
}

impl std::fmt::Debug for ShellSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShellSink").finish_non_exhaustive()
    }
}

impl ShellSink {
    /// A sink writing to `out`.
    #[must_use]
    pub fn new(out: Box<dyn Write>) -> Self {
        ShellSink { out }
    }
}

impl Sink for ShellSink {
    fn handle(&mut self, event: &Event) {
        if let Event::ShellLine { line } = event {
            let _ = writeln!(self.out, "{line}");
        }
    }

    fn finish(&mut self) {
        let _ = self.out.flush();
    }
}

/// The plan as one entry per component, in the order it was planned.
///
/// A component runs when any of its phases will, and carries a reason only
/// when every one of them is skipped -- a component skipped in `install` and
/// running in `install_configure` is a component that runs.
pub(crate) fn by_component(
    steps: &[meowctl_common::PlannedStep],
) -> Vec<(meowctl_common::ComponentId, Option<SkipReason>)> {
    let mut order: Vec<meowctl_common::ComponentId> = Vec::new();
    let mut reasons: std::collections::BTreeMap<&meowctl_common::ComponentId, Option<SkipReason>> =
        std::collections::BTreeMap::new();

    for step in steps {
        if !order.contains(&step.component) {
            order.push(step.component.clone());
            reasons.insert(&step.component, step.skipped.clone());
            continue;
        }
        // One phase that runs is enough to make the component one that runs.
        if step.skipped.is_none() {
            reasons.insert(&step.component, None);
        }
    }

    order
        .iter()
        .map(|component| (component.clone(), reasons.get(component).cloned().flatten()))
        .collect()
}

/// Why a component was skipped, in words a user can act on.
pub(crate) fn describe(reason: &SkipReason) -> String {
    match reason {
        SkipReason::AlreadyCompleted => "already done".to_owned(),
        SkipReason::FilteredOut => "not in the filter".to_owned(),
        SkipReason::PlatformMismatch { guard } => format!("not for this machine ({guard})"),
    }
}

/// Which role a message level renders as.
pub(crate) const fn role_of(level: Level) -> Role {
    match level {
        Level::Debug | Level::Info => Role::Info,
        Level::Warn => Role::Warning,
        Level::Error => Role::Failure,
    }
}

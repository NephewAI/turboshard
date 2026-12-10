//! This module holds a step from the config or from a composite action, in one
//! common shape.

mod composite;
mod group;
mod job;
mod written_text;

use turboshard_config::StepId;
use turboshard_plan::EnvVar;

use crate::check::recipe::ActionTarget;

/// The work that a step does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StepWork {
    /// A script that a shell runs.
    Run {
        /// The script text.
        script: String,
        /// The shell, given by name or as a command with `{0}`, or `None` for
        /// the default.
        shell: Option<String>,
        /// The directory where the script runs, relative to the workspace, or
        /// `None` for the workspace.
        directory: Option<String>,
    },
    /// An action.
    Uses {
        /// What the `uses` points at.
        uses: ActionTarget,
        /// The inputs that the step gives, as names with texts.
        with: Vec<(String, String)>,
    },
    /// A control step that waits for background steps or cancels one.
    Control(ControlWork),
}

/// What a control step does to the background steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ControlWork {
    /// A wait for the background steps with these ids.
    Wait {
        /// The ids of the steps to wait for.
        ids: Vec<StepId>,
    },
    /// A wait for every background step that has not finished.
    WaitAll,
    /// A stop of one background step.
    Cancel {
        /// The id of the step to stop.
        id: StepId,
    },
}

/// Whether a step runs before the next step starts or beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepMode {
    /// The next step starts when this one has finished.
    Foreground,
    /// The next step starts at once; a later wait or the end of the setup waits
    /// for this one.
    Background,
}

/// A step to run, from `steps:` in the config or from a composite action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StepSpec {
    /// The id that `steps.<id>` reads, or `None` when the step has none.
    pub(crate) id: Option<StepId>,
    /// The name of the step for the log, or `None` when it has none.
    pub(crate) name: Option<String>,
    /// The `if` condition, bare or wrapped in `${{ }}`, or `None` when it has
    /// none.
    pub(crate) condition: Option<String>,
    /// The env of the step, with its texts.
    pub(crate) env: Vec<(EnvVar, String)>,
    /// The `continue-on-error` text, or `None` when the step is not tolerant of
    /// failure.
    pub(crate) tolerate: Option<String>,
    /// Whether the step runs in the background.
    pub(crate) mode: StepMode,
    /// The work that the step does.
    pub(crate) work: StepWork,
}

/// What starts the id that a `parallel` group gives a step without one.
pub(crate) const GENERATED_ID_PREFIX: &str = "__";

impl StepSpec {
    /// Returns the id that `steps.<id>` reads, which is none for the id that a
    /// `parallel` group generated.
    pub(crate) fn exposed_id(&self) -> Option<&StepId> {
        self.id
            .as_ref()
            .filter(|id| !id.0.starts_with(GENERATED_ID_PREFIX))
    }

    /// Makes an absent `if` mean `always()`, as it does for a post step.
    pub(crate) fn with_always_default(mut self) -> Self {
        self.condition.get_or_insert_with(|| "always()".to_owned());
        self
    }

    /// Returns what to call the step in messages: its id, its name or its
    /// place.
    pub(crate) fn step_label(&self, index: usize) -> String {
        let named = self
            .exposed_id()
            .cloned()
            .or_else(|| self.name.as_deref().map(StepId::from));
        named.map_or_else(|| format!("#{}", index.saturating_add(1)), |id| id.0)
    }

    /// Returns every text of the step, other than the `if`, that may hold
    /// expressions.
    pub(crate) fn step_texts(&self) -> Vec<&String> {
        let own = self
            .name
            .iter()
            .chain(self.tolerate.iter())
            .chain(self.env.iter().map(|(_, text)| text));
        let work: Vec<&String> = match &self.work {
            StepWork::Run {
                script,
                shell,
                directory,
            } => std::iter::once(script)
                .chain(shell)
                .chain(directory)
                .collect(),
            StepWork::Uses { with, .. } => {
                with.iter().map(|(_, text)| text).collect()
            }
            StepWork::Control(_) => Vec::new(),
        };
        own.chain(work).collect()
    }
}

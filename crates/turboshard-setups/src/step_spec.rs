//! A step from the config or from a composite action, in one shape.

mod composite_step_spec;
mod job_step_spec;
mod written_text;

use turboshard_config::StepId;
use turboshard_plan::EnvVar;

use crate::setup_recipe::ActionTarget;

/// A step's work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StepWork {
    /// A script for a shell.
    Run {
        /// The script.
        script: String,
        /// The shell, by name or as a command with `{0}`.
        shell: Option<String>,
        /// Where it runs, relative to the workspace.
        directory: Option<String>,
    },
    /// An action.
    Uses {
        /// What its `uses` points at.
        uses: ActionTarget,
        /// Its inputs.
        with: Vec<(String, String)>,
    },
}

/// A step to run: from `steps:` in the config or from a composite action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StepSpec {
    /// Its id, which `steps.<id>` reads.
    pub(crate) id: Option<StepId>,
    /// Its name, for the log.
    pub(crate) name: Option<String>,
    /// Its `if`, bare or wrapped.
    pub(crate) condition: Option<String>,
    /// Its env.
    pub(crate) env: Vec<(EnvVar, String)>,
    /// Its `continue-on-error`.
    pub(crate) tolerate: Option<String>,
    /// What it does.
    pub(crate) work: StepWork,
}

impl StepSpec {
    /// Makes an absent `if` mean `always()`, as a post step's does.
    pub(crate) fn with_always_default(mut self) -> Self {
        self.condition.get_or_insert_with(|| "always()".to_owned());
        self
    }

    /// What to call the step in messages: its id, its name, or its place.
    pub(crate) fn step_label(&self, index: usize) -> String {
        let named = self
            .id
            .clone()
            .or_else(|| self.name.as_deref().map(StepId::from));
        named.map_or_else(|| format!("#{}", index.saturating_add(1)), |id| id.0)
    }

    /// Every text but the `if` that may hold expressions.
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
        };
        own.chain(work).collect()
    }
}

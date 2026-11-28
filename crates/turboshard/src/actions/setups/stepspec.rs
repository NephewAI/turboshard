//! A step from the config or from a composite action, in one shape.

mod composite;
mod job;
mod written;

use turboshard_plan::EnvVar;

use super::expr::ExprText;
use super::spec::{ActionRefError, ActionUse, StepId, Target};
use crate::environment::{InputName, Reason};

/// A step's work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StepWork {
    /// A script for a shell.
    Run {
        /// The script.
        script: ExprText,
        /// The shell, by name or as a command with `{0}`.
        shell: Option<ExprText>,
        /// Where it runs, relative to the workspace.
        directory: Option<ExprText>,
    },
    /// An action.
    Uses {
        /// What its `uses` names.
        uses: Used,
        /// Its inputs.
        with: Vec<(InputName, ExprText)>,
    },
}

/// A `uses`: its text, and the target it reads as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Used {
    /// As written.
    pub(crate) text: StepId,
    /// Where it points, or why it can't be run.
    pub(crate) target: Result<Target, ActionRefError>,
}

impl Used {
    /// Reads `uses` text once.
    fn read(text: String) -> Self {
        Self {
            target: text.parse(),
            text: StepId::from(text),
        }
    }
}

/// A step to run: from `steps:` in the config or from a composite action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StepSpec {
    /// Its id, which `steps.<id>` reads.
    pub(crate) id: Option<StepId>,
    /// Its name, for the log.
    pub(crate) name: Option<ExprText>,
    /// Its `if`, bare or wrapped.
    pub(crate) condition: Option<ExprText>,
    /// Its env.
    pub(crate) env: Vec<(EnvVar, ExprText)>,
    /// Its `continue-on-error`.
    pub(crate) tolerate: Option<ExprText>,
    /// What it does.
    pub(crate) work: StepWork,
    /// Parts of it written as expressions where a map belongs.
    pub(crate) unsupported: Vec<Reason>,
}

/// Whether text is an expression as it stands, as an `if` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bareness {
    /// The whole text is an expression unless it holds `${{`.
    Bare,
    /// Only what lies inside `${{ }}` is.
    Wrapped,
}

impl StepSpec {
    /// The step that runs a setup's action, whose id is the capability's name.
    pub(crate) fn action(
        capability: &turboshard_plan::CapName,
        used: &ActionUse,
    ) -> Self {
        Self {
            id: Some(StepId::from(capability.to_string())),
            name: None,
            condition: None,
            env: used
                .env
                .iter()
                .map(|(k, v)| (k.clone(), ExprText::from(v.as_ref())))
                .collect(),
            tolerate: None,
            work: StepWork::Uses {
                uses: Used {
                    text: StepId::from(used.uses.to_string()),
                    target: Ok(Target::from(&used.uses)),
                },
                with: used
                    .with
                    .iter()
                    .map(|(k, v)| (k.clone(), ExprText::from(v.as_ref())))
                    .collect(),
            },
            unsupported: Vec::new(),
        }
    }

    /// What to call the step in messages: its id, its name, or its place.
    pub(crate) fn label(&self, index: usize) -> StepId {
        let named = self
            .id
            .clone()
            .or_else(|| self.name.as_ref().map(|n| StepId::from(n.as_ref())));
        named.unwrap_or_else(|| {
            StepId::from(format!("#{}", index.saturating_add(1)))
        })
    }

    /// Every text but the `if` that may hold expressions.
    pub(crate) fn texts(&self) -> Vec<&ExprText> {
        let own = self
            .name
            .iter()
            .chain(self.tolerate.iter())
            .chain(self.env.iter().map(|(_, text)| text));
        let work: Vec<&ExprText> = match &self.work {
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

//! This module builds a step spec from the config's `steps:`.

use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};

use super::written_text::{StepFields, write_keyed_texts, write_string_text};
use super::{StepSpec, StepWork};
use crate::InvalidSetupError;
use crate::check::recipe::ActionTarget;

impl StepSpec {
    /// Builds the step spec from a step of the config's `steps:`. A step that
    /// only a workflow can run has no spec.
    pub(crate) fn from_job(step: &JobStep) -> Result<Self, InvalidSetupError> {
        match step {
            JobStep::Run(run) => Self::from_run(run),
            JobStep::Uses(uses) => Self::from_uses(uses),
            _ => Err(InvalidSetupError::Unsupported {
                reason: String::from(
                    "only `run` and `uses` steps run in a setup",
                ),
            }),
        }
    }

    /// Builds the step spec of a job step that runs a script.
    fn from_run(run: &RunStep) -> Result<Self, InvalidSetupError> {
        StepFields::from(&run.shared).into_spec(StepWork::Run {
            script: String::from(run.run.as_str()),
            shell: run.shell.as_ref().map(write_string_text),
            directory: run.working_directory.as_deref().map(String::from),
        })
    }

    /// Builds the step spec of a job step that uses an action.
    fn from_uses(step: &UsesStep) -> Result<Self, InvalidSetupError> {
        let with = write_keyed_texts::<String>(&step.with)?;
        StepFields::from(&step.shared).into_spec(StepWork::Uses {
            uses: ActionTarget::try_from(&step.uses)?,
            with,
        })
    }
}

impl<'a> From<&'a SharedStepFields> for StepFields<'a> {
    fn from(shared: &'a SharedStepFields) -> Self {
        Self {
            id: shared.id.as_deref(),
            name: shared.name.as_deref(),
            condition: shared.r#if.as_ref(),
            env: &shared.env,
            tolerate: &shared.continue_on_error,
        }
    }
}

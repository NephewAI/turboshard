//! A step from the config's `steps:`.

use crate::expr::write_condition_text;
use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};
use turboshard_config::StepId;

use super::written_text::{
    write_keyed_texts, write_string_text, write_tolerate_text,
};
use super::{StepSpec, StepWork};
use crate::check::InvalidSetupError;
use crate::setup_recipe::ActionTarget;

impl StepSpec {
    /// The step from a config's `steps:`; a workflow-only step has no spec.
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

    /// A job step that runs a script.
    fn from_run(run: &RunStep) -> Result<Self, InvalidSetupError> {
        Self::with_shared_fields(
            &run.shared,
            StepWork::Run {
                script: String::from(run.run.as_str()),
                shell: run.shell.as_ref().map(write_string_text),
                directory: run.working_directory.as_deref().map(String::from),
            },
        )
    }

    /// A job step that uses an action.
    fn from_uses(step: &UsesStep) -> Result<Self, InvalidSetupError> {
        let with = write_keyed_texts::<String>(&step.with)?;
        Self::with_shared_fields(
            &step.shared,
            StepWork::Uses {
                uses: ActionTarget::try_from(&step.uses)?,
                with,
            },
        )
    }

    /// The fields every job step has, around its work.
    fn with_shared_fields(
        shared: &SharedStepFields,
        work: StepWork,
    ) -> Result<Self, InvalidSetupError> {
        Ok(Self {
            id: shared.id.as_deref().map(StepId::from),
            name: shared.name.as_deref().map(String::from),
            condition: shared.r#if.as_ref().map(write_condition_text),
            env: write_keyed_texts(&shared.env)?,
            tolerate: write_tolerate_text(&shared.continue_on_error),
            work,
        })
    }
}

impl StepSpec {
    /// The specs of a config's `steps:`, or why one can't run in a setup.
    pub(crate) fn from_job_steps(
        steps: &[JobStep],
    ) -> Result<Vec<Self>, InvalidSetupError> {
        steps.iter().map(Self::from_job).collect()
    }
}

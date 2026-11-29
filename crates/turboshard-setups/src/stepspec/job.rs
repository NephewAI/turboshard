//! A step from the config's `steps:`.

use crate::expr::condition_text;
use crate::spec::StepId;
use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};

use super::written::WrittenFields;
use super::{StepSpec, StepWork};

impl StepSpec {
    /// The step from a config's `steps:`; a workflow-only step has no spec.
    pub(crate) fn from_job(step: &JobStep) -> Result<Self, String> {
        match step {
            JobStep::Run(run) => Self::from_run(run),
            JobStep::Uses(uses) => Self::from_uses(uses),
            _ => {
                Err(String::from("only `run` and `uses` steps run in a setup"))
            }
        }
    }

    /// A job step that runs a script.
    fn from_run(run: &RunStep) -> Result<Self, String> {
        Self::with_shared_fields(
            &run.shared,
            StepWork::Run {
                script: String::from(run.run.as_str()),
                shell: run.shell.as_ref().map(WrittenFields::render_text),
                directory: run.working_directory.as_deref().map(String::from),
            },
        )
    }

    /// A job step that uses an action.
    fn from_uses(step: &UsesStep) -> Result<Self, String> {
        let with = WrittenFields::render_pairs::<String>(&step.with)?;
        Self::with_shared_fields(
            &step.shared,
            StepWork::Uses {
                uses: WrittenFields::render_uses(&step.uses),
                with,
            },
        )
    }

    /// The fields every job step has, around its work.
    fn with_shared_fields(
        shared: &SharedStepFields,
        work: StepWork,
    ) -> Result<Self, String> {
        Ok(Self {
            id: shared.id.as_deref().map(StepId::from),
            name: shared.name.as_deref().map(String::from),
            condition: shared.r#if.as_ref().map(condition_text),
            env: WrittenFields::render_pairs(&shared.env)?,
            tolerate: WrittenFields::render_tolerate(&shared.continue_on_error),
            work,
        })
    }
}

//! A step from the config's `steps:`.

use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};

use super::super::expr::ExprText;
use super::super::spec::StepId;
use super::written::Written;
use super::{StepSpec, StepWork};
use crate::environment::{InputName, Reason};

impl StepSpec {
    /// The step from a config's `steps:`; a workflow-only step has no spec.
    pub(crate) fn from_job(step: &JobStep) -> Result<Self, Reason> {
        match step {
            JobStep::Run(run) => Self::from_run(run),
            JobStep::Uses(uses) => Self::from_uses(uses),
            _ => {
                Err(Reason::from("only `run` and `uses` steps run in a setup"))
            }
        }
    }

    /// A job step that runs a script.
    fn from_run(run: &RunStep) -> Result<Self, Reason> {
        Self::shared(
            &run.shared,
            StepWork::Run {
                script: ExprText::from(run.run.as_str()),
                shell: run.shell.as_ref().map(Written::text_of),
                directory: run.working_directory.as_deref().map(ExprText::from),
            },
        )
    }

    /// A job step that uses an action.
    fn from_uses(step: &UsesStep) -> Result<Self, Reason> {
        let with = Written::pairs::<InputName>(&step.with)?;
        Self::shared(
            &step.shared,
            StepWork::Uses {
                uses: StepId::from(Written::raw(&step.uses)),
                with,
            },
        )
    }

    /// The fields every job step has, around its work.
    fn shared(
        shared: &SharedStepFields,
        work: StepWork,
    ) -> Result<Self, Reason> {
        Ok(Self {
            id: shared.id.as_deref().map(StepId::from),
            name: shared.name.as_deref().map(ExprText::from),
            condition: shared.r#if.as_ref().map(Written::condition_of),
            env: Written::pairs(&shared.env)?,
            tolerate: Written::tolerate_of(&shared.continue_on_error),
            work,
        })
    }
}

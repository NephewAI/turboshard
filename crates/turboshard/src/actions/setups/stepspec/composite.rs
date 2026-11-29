//! A step from a composite action's `steps:`.

use crate::actions::setups::spec::StepId;
use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};

use super::written::Written;
use super::{StepSpec, StepWork};

impl StepSpec {
    /// The step from a composite action's `steps:`.
    pub(crate) fn from_action(step: &ActionStep) -> Result<Self, String> {
        let work = match &step.body {
            ActionBody::Run {
                run,
                shell,
                working_directory,
            } => StepWork::Run {
                script: String::from(run.as_str()),
                shell: Some(Written::text_of(shell)),
                directory: working_directory.as_deref().map(String::from),
            },
            ActionBody::Uses { uses, with } => StepWork::Uses {
                uses: Written::raw(uses),
                with: Written::pairs::<String>(with)?,
            },
        };
        Ok(Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(String::from),
            condition: step.r#if.as_ref().map(Written::condition_of),
            env: Written::pairs(&step.env)?,
            tolerate: Written::tolerate_of(&step.continue_on_error),
            work,
        })
    }
}

//! A step from a composite action's `steps:`.

use crate::expr::condition_text;
use crate::spec::StepId;
use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};

use super::written::WrittenFields;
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
                shell: Some(WrittenFields::render_text(shell)),
                directory: working_directory.as_deref().map(String::from),
            },
            ActionBody::Uses { uses, with } => StepWork::Uses {
                uses: WrittenFields::render_uses(uses),
                with: WrittenFields::render_pairs::<String>(with)?,
            },
        };
        Ok(Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(String::from),
            condition: step.r#if.as_ref().map(condition_text),
            env: WrittenFields::render_pairs(&step.env)?,
            tolerate: WrittenFields::render_tolerate(&step.continue_on_error),
            work,
        })
    }
}

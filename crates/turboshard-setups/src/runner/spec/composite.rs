//! This module builds a step spec from a composite action's `steps:`.

use crate::expr::write_condition_text;
use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};
use turboshard_config::StepId;

use super::written_text::{
    write_keyed_texts, write_string_text, write_tolerate_text,
};
use super::{StepSpec, StepWork};
use crate::InvalidSetupError;
use crate::check::recipe::ActionTarget;

impl StepSpec {
    /// Builds the step spec from a step of a composite action's `steps:`.
    pub(crate) fn from_action(
        step: &ActionStep,
    ) -> Result<Self, InvalidSetupError> {
        let work = match &step.body {
            ActionBody::Run {
                run,
                shell,
                working_directory,
            } => StepWork::Run {
                script: String::from(run.as_str()),
                shell: Some(write_string_text(shell)),
                directory: working_directory.as_deref().map(String::from),
            },
            ActionBody::Uses { uses, with } => StepWork::Uses {
                uses: ActionTarget::try_from(uses)?,
                with: write_keyed_texts::<String>(with)?,
            },
        };
        Ok(Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(String::from),
            condition: step.r#if.as_ref().map(write_condition_text),
            env: write_keyed_texts(&step.env)?,
            tolerate: write_tolerate_text(&step.continue_on_error),
            work,
        })
    }
}

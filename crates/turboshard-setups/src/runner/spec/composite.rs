//! This module builds a step spec from a composite action's `steps:`.

use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};

use super::written_text::{StepFields, write_keyed_texts, write_string_text};
use super::{StepMode, StepSpec, StepWork};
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
        StepFields {
            id: step.id.as_deref(),
            name: step.name.as_deref(),
            condition: step.r#if.as_ref(),
            env: &step.env,
            tolerate: &step.continue_on_error,
            mode: StepMode::Foreground,
        }
        .into_spec(work)
    }
}

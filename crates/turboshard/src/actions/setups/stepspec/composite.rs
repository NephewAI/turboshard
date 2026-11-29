//! A step from a composite action's `steps:`.

use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};

use super::super::expr::ExprText;
use super::super::spec::StepId;
use super::written::Written;
use super::{StepSpec, StepWork};
use crate::environment::{InputName, Reason};

impl StepSpec {
    /// The step from a composite action's `steps:`.
    pub(crate) fn from_action(step: &ActionStep) -> Result<Self, Reason> {
        let work = match &step.body {
            ActionBody::Run {
                run,
                shell,
                working_directory,
            } => StepWork::Run {
                script: ExprText::from(run.as_str()),
                shell: Some(Written::text_of(shell)),
                directory: working_directory.as_deref().map(ExprText::from),
            },
            ActionBody::Uses { uses, with } => StepWork::Uses {
                uses: StepId::from(Written::raw(uses)),
                with: Written::pairs::<InputName>(with)?,
            },
        };
        Ok(Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(ExprText::from),
            condition: step.r#if.as_ref().map(Written::condition_of),
            env: Written::pairs(&step.env)?,
            tolerate: Written::tolerate_of(&step.continue_on_error),
            work,
        })
    }
}

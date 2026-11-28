//! A step from a composite action's `steps:`.

use github_actions_models::action::{
    Step as ActionStep, StepBody as ActionBody,
};

use super::super::expr::ExprText;
use super::super::spec::StepId;
use super::written::Written;
use super::{StepSpec, StepWork, Used};
use crate::environment::{InputName, Reason};

impl StepSpec {
    /// The step from a composite action's `steps:`.
    pub(crate) fn from_action(step: &ActionStep) -> Self {
        let (env, mut unsupported) = Written::pairs(&step.env);
        let work = Self::work_of(&step.body, &mut unsupported);
        Self {
            id: step.id.as_deref().map(StepId::from),
            name: step.name.as_deref().map(ExprText::from),
            condition: step.r#if.as_ref().map(Written::condition_of),
            env,
            tolerate: Written::tolerate_of(&step.continue_on_error),
            work,
            unsupported,
        }
    }

    /// What a composite step does; notes what it can't read in `unsupported`.
    fn work_of(body: &ActionBody, unsupported: &mut Vec<Reason>) -> StepWork {
        match body {
            ActionBody::Run {
                run,
                shell,
                working_directory,
            } => StepWork::Run {
                script: ExprText::from(run.as_str()),
                shell: Some(Written::text_of(shell)),
                directory: working_directory.as_deref().map(ExprText::from),
            },
            ActionBody::Uses { uses, with } => {
                let (with, plain) = Written::pairs::<InputName>(with);
                unsupported.extend(plain);
                StepWork::Uses {
                    uses: Used::read(Written::raw(uses)),
                    with: with
                        .into_iter()
                        .map(|(k, v)| (InputName::from(k.as_ref()), v))
                        .collect(),
                }
            }
        }
    }
}

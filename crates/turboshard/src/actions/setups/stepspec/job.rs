//! A step from the config's `steps:`.

use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};

use super::super::expr::ExprText;
use super::super::spec::StepId;
use super::written::Written;
use super::{StepSpec, StepWork, Used};
use crate::environment::{InputName, Reason};

impl StepSpec {
    /// The step from a config's `steps:`; a workflow-only step is unsupported.
    pub(crate) fn from_job(step: &JobStep) -> Self {
        match step {
            JobStep::Run(run) => Self::from_run(run),
            JobStep::Uses(uses) => Self::from_uses(uses),
            _ => Self::foreign(),
        }
    }

    /// A step only a workflow can run, which no setup can.
    fn foreign() -> Self {
        let work = StepWork::Run {
            script: ExprText::from(""),
            shell: None,
            directory: None,
        };
        Self {
            id: None,
            name: None,
            condition: None,
            env: Vec::new(),
            tolerate: None,
            work,
            unsupported: vec![Reason::from(
                "only `run` and `uses` steps run in a setup",
            )],
        }
    }

    /// A job step that runs a script.
    fn from_run(run: &RunStep) -> Self {
        let mut spec = Self::shared(&run.shared);
        spec.work = StepWork::Run {
            script: ExprText::from(run.run.as_str()),
            shell: run.shell.as_ref().map(Written::text_of),
            directory: run.working_directory.as_deref().map(ExprText::from),
        };
        spec
    }

    /// A job step that uses an action.
    fn from_uses(step: &UsesStep) -> Self {
        let mut spec = Self::shared(&step.shared);
        let (with, plain) = Written::pairs::<InputName>(&step.with);
        spec.unsupported.extend(plain);
        spec.work = StepWork::Uses {
            uses: Used::read(Written::raw(&step.uses)),
            with: with
                .into_iter()
                .map(|(k, v)| (InputName::from(k.as_ref()), v))
                .collect(),
        };
        spec
    }

    /// The fields every job step has.
    fn shared(shared: &SharedStepFields) -> Self {
        let (env, unsupported) = Written::pairs(&shared.env);
        Self {
            id: shared.id.as_deref().map(StepId::from),
            name: shared.name.as_deref().map(ExprText::from),
            condition: shared.r#if.as_ref().map(Written::condition_of),
            env,
            tolerate: Written::tolerate_of(&shared.continue_on_error),
            work: StepWork::Run {
                script: ExprText::from(""),
                shell: None,
                directory: None,
            },
            unsupported,
        }
    }
}

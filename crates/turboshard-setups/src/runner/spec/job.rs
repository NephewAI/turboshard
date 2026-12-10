//! This module builds a step spec from the config's `steps:`.

use github_actions_models::workflow::job::{
    RunStep, SharedStepFields, Step as JobStep, UsesStep,
};

use super::written_text::{StepFields, write_keyed_texts, write_string_text};
use super::{ControlWork, StepMode, StepSpec, StepWork};
use turboshard_config::StepId;

use crate::InvalidSetupError;
use crate::check::recipe::ActionTarget;

impl ControlWork {
    /// Builds the wait for the steps with these ids.
    fn from_waited(ids: &[String]) -> Self {
        Self::Wait {
            ids: ids.iter().map(|id| StepId::from(id.as_str())).collect(),
        }
    }
}

impl StepSpec {
    /// Builds the specs of a step of the config's `steps:`: one for a step, and
    /// for a `parallel` group its steps as background steps then a wait for
    /// exactly those steps. `place` tells the groups of a setup apart.
    pub(crate) fn expand_job(
        step: &JobStep,
        place: usize,
    ) -> Vec<Result<Self, InvalidSetupError>> {
        match step {
            JobStep::Run(run) => vec![Self::from_run(run)],
            JobStep::Uses(uses) => vec![Self::from_uses(uses)],
            JobStep::Wait { name, id, wait } => vec![Ok(Self::from_control(
                id.as_deref(),
                name.as_deref(),
                StepWork::Control(ControlWork::from_waited(wait)),
            ))],
            JobStep::WaitAll { name, id, .. } => vec![Ok(Self::from_control(
                id.as_deref(),
                name.as_deref(),
                StepWork::Control(ControlWork::WaitAll),
            ))],
            JobStep::Cancel { name, id, cancel } => {
                vec![Ok(Self::from_control(
                    id.as_deref(),
                    name.as_deref(),
                    StepWork::Control(ControlWork::Cancel {
                        id: StepId::from(cancel.as_str()),
                    }),
                ))]
            }
            JobStep::Parallel { parallel } => {
                Self::expand_group(parallel, place)
            }
        }
    }

    /// Builds the step spec of a wait or cancel step, which always runs and
    /// takes no `if`.
    pub(super) fn from_control(
        id: Option<&str>,
        name: Option<&str>,
        work: StepWork,
    ) -> Self {
        Self {
            id: id.map(StepId::from),
            name: name.map(String::from),
            condition: Some(String::from("always()")),
            env: Vec::new(),
            tolerate: None,
            mode: StepMode::Foreground,
            work,
        }
    }

    /// Builds the step spec of a job step that runs a script.
    pub(super) fn from_run(run: &RunStep) -> Result<Self, InvalidSetupError> {
        StepFields::from(&run.shared).into_spec(StepWork::Run {
            script: String::from(run.run.as_str()),
            shell: run.shell.as_ref().map(write_string_text),
            directory: run.working_directory.as_deref().map(String::from),
        })
    }

    /// Builds the step spec of a job step that uses an action.
    pub(super) fn from_uses(
        step: &UsesStep,
    ) -> Result<Self, InvalidSetupError> {
        let with = write_keyed_texts::<String>(&step.with)?;
        StepFields::from(&step.shared).into_spec(StepWork::Uses {
            uses: ActionTarget::try_from(&step.uses)?,
            with,
        })
    }
}

impl<'a> From<&'a SharedStepFields> for StepFields<'a> {
    fn from(shared: &'a SharedStepFields) -> Self {
        Self {
            id: shared.id.as_deref(),
            name: shared.name.as_deref(),
            condition: shared.r#if.as_ref(),
            env: &shared.env,
            tolerate: &shared.continue_on_error,
            mode: if shared.background {
                StepMode::Background
            } else {
                StepMode::Foreground
            },
        }
    }
}

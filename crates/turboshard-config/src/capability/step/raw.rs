//! The step as the file writes it, and its conversion into an action step, a
//! script step or a background control step.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};
use turboshard_plan::EnvVar;

use super::{
    ControlAction, ControlStep, ParallelStep, ScalarText, SetupStep,
    StepAction, StepId, StepInput, WaitAllMarker, WaitedIds, WorkStep,
};
use crate::ConfigError;
use crate::capability::action::ActionRef;

mod control;
mod parallel;

/// The keys of a step as written; `uses`, `run`, `wait`, `wait-all` and
/// `cancel` exclude each other.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawStep {
    /// The id that later steps use to read this step's outputs.
    id: Option<StepId>,
    /// The name that the log shows for the step.
    name: Option<String>,
    /// The step's `if` expression.
    #[serde(rename = "if")]
    condition: Option<String>,
    /// The action to run.
    uses: Option<ActionRef>,
    /// The inputs passed to the action.
    with: BTreeMap<StepInput, ScalarText>,
    /// The script text.
    run: Option<String>,
    /// The shell that runs the script.
    shell: Option<String>,
    /// The environment variables set for the step.
    env: BTreeMap<EnvVar, ScalarText>,
    /// The directory that the step runs in.
    working_directory: Option<String>,
    /// Whether the job ignores a failure of this step.
    continue_on_error: Option<ScalarText>,
    /// The number of minutes before GitHub cancels the step.
    timeout_minutes: Option<ScalarText>,
    /// Whether the step runs in the background.
    background: Option<ScalarText>,
    /// The background steps to wait for.
    wait: Option<WaitedIds>,
    /// The marker that waits for every background step; the key may have no
    /// value.
    #[serde(deserialize_with = "read_present_marker")]
    wait_all: Option<WaitAllMarker>,
    /// The background step to stop.
    cancel: Option<StepId>,
    /// The steps that run together in a group.
    parallel: Option<Vec<RawStep>>,
}

/// The read of a marker key, which is `Some` whenever the key is present.
type MarkerRead<E> = Result<Option<WaitAllMarker>, E>;

/// Reads a key that is present even when it has no value.
fn read_present_marker<'de, D: Deserializer<'de>>(
    de: D,
) -> MarkerRead<D::Error> {
    WaitAllMarker::deserialize(de).map(Some)
}

impl TryFrom<RawStep> for SetupStep {
    type Error = ConfigError;

    fn try_from(mut raw: RawStep) -> Result<Self, ConfigError> {
        let Some(control) = raw.take_control_action() else {
            return raw.into_group_or_work_step();
        };
        control.map(|action| {
            Self::Control(ControlStep {
                id: raw.id,
                name: raw.name,
                continue_on_error: raw.continue_on_error,
                action,
            })
        })
    }
}

impl RawStep {
    /// Builds a parallel step when the step has `parallel`, and a work step
    /// otherwise.
    fn into_group_or_work_step(mut self) -> Result<SetupStep, ConfigError> {
        let Some(group) = self.take_parallel_step() else {
            return self.into_work_step().map(SetupStep::Work);
        };
        group.map(SetupStep::Parallel)
    }

    /// Builds the step that uses an action or runs a script.
    fn into_work_step(mut self) -> Result<Box<WorkStep>, ConfigError> {
        let action = self.take_work_action()?;
        Ok(Box::new(WorkStep {
            id: self.id,
            name: self.name,
            condition: self.condition,
            action,
            env: self.env,
            working_directory: self.working_directory,
            continue_on_error: self.continue_on_error,
            timeout_minutes: self.timeout_minutes,
            background: self.background,
        }))
    }

    /// Builds the action of a step that uses an action or runs a script.
    fn take_work_action(&mut self) -> Result<StepAction, ConfigError> {
        match (self.uses.take(), self.run.take()) {
            (None, None) => Err(ConfigError::NeitherUsesNorRun),
            (Some(_), Some(_)) => Err(ConfigError::BothUsesAndRun),
            (Some(_), None) if self.shell.is_some() => {
                Err(ConfigError::ShellOnUses)
            }
            (None, Some(_)) if !self.with.is_empty() => {
                Err(ConfigError::WithOnRun)
            }
            (Some(uses), None) => Ok(StepAction::Uses {
                uses,
                with: std::mem::take(&mut self.with),
            }),
            (None, Some(run)) => Ok(StepAction::Run {
                run,
                shell: self.shell.take(),
            }),
        }
    }
}

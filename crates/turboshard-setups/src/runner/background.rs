//! This module holds the background steps that a setup started, which the
//! steps that wait for them or cancel them take over.

mod conclude;
mod task;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use turboshard_config::StepId;

use super::log::RunLog;
use super::settled::SettledStep;
use super::spec::{ControlWork, StepSpec, StepWork};
use super::{SharedSetupState, StepFrame};
use crate::SetupError;
use crate::running::exports::SetupExports;

/// How many background steps run at once; the others wait for a slot.
const MAX_RUNNING_STEPS: usize = 10;

/// A background step that has started and that no step has waited for yet.
struct StartedStep {
    /// The step as the config wrote it.
    spec: StepSpec,
    /// The level of steps that the step belongs to.
    frame: StepFrame,
    /// The label that names the step in logs and errors.
    label: String,
    /// Stops the step's process when cancelled.
    cancel: CancellationToken,
    /// The task that runs the step.
    task: JoinHandle<FinishedStep>,
}

/// What a background step left when it ended, which the setup takes over when
/// a step waits for it.
struct FinishedStep {
    /// How the step ended.
    settled: SettledStep,
    /// The env and path that the step wrote.
    exports: SetupExports,
    /// What the step printed.
    log: RunLog,
}

/// # Background Steps
///
/// The background steps that a setup started and the failures that nobody has
/// seen yet. A step that a `cancel` step names, in `steps` or in `post`, stays
/// running when the setup's other steps have finished.
pub(crate) struct BackgroundSteps {
    /// Holds a slot for each running step.
    slots: Arc<Semaphore>,
    /// The ids of the steps that a `cancel` step names.
    kept: BTreeSet<StepId>,
    /// The steps that started and that no wait or cancel has taken.
    started: Mutex<Vec<StartedStep>>,
    /// The failures of cancelled steps that ended before their `cancel`.
    unreported: Mutex<Vec<SetupError>>,
}

impl Default for BackgroundSteps {
    fn default() -> Self {
        Self::keeping_cancelled(&[])
    }
}

impl Drop for BackgroundSteps {
    /// Stops the steps that still run.
    fn drop(&mut self) {
        self.started
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .for_each(|step| step.task.abort());
    }
}

impl BackgroundSteps {
    /// Creates the registry of a setup whose steps are `lists`, keeping the
    /// steps that any of them cancels.
    pub(crate) fn keeping_cancelled(lists: &[&[StepSpec]]) -> Self {
        let kept = lists
            .iter()
            .flat_map(|steps| steps.iter())
            .filter_map(|spec| match &spec.work {
                StepWork::Control(ControlWork::Cancel { id }) => {
                    Some(id.clone())
                }
                _ => None,
            })
            .collect();
        Self {
            slots: Arc::new(Semaphore::new(MAX_RUNNING_STEPS)),
            kept,
            started: Mutex::default(),
            unreported: Mutex::default(),
        }
    }

    /// Removes and returns the started steps that `wanted` picks.
    fn take_where(
        &self,
        wanted: impl Fn(&StartedStep) -> bool,
    ) -> Vec<StartedStep> {
        let mut started = SharedSetupState::lock_cell(&self.started);
        let (taken, rest) =
            std::mem::take(&mut *started).into_iter().partition(wanted);
        *started = rest;
        taken
    }

    /// Returns the first failure that nobody has seen, or `Ok` when there is
    /// none.
    fn take_unreported(&self) -> Result<(), SetupError> {
        let mut unreported = SharedSetupState::lock_cell(&self.unreported);
        std::mem::take(&mut *unreported)
            .into_iter()
            .next()
            .map_or(Ok(()), Err)
    }
}

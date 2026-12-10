//! This module holds how a step ended and whether its failure counts against
//! the setup.

use super::{StepFrame, StepOutputs};
use crate::SetupError;
use crate::runner::log::RunLog;
use crate::runner::record::{StepOutcome, StepRecord};
use crate::runner::spec::StepSpec;

/// The result of a step and the failure that may count against the setup.
pub(super) struct SettledStep {
    /// The result that `steps.<id>` reads.
    record: StepRecord,
    /// The failure, or `None` when the step did not fail.
    error: Option<SetupError>,
    /// Whether `continue-on-error` lets the failure pass.
    tolerated: bool,
}

impl SettledStep {
    /// Creates the result of a step that did not run.
    pub(super) fn build_skipped() -> Self {
        Self {
            record: StepRecord {
                outputs: StepOutputs::new(),
                outcome: StepOutcome::Skipped,
                conclusion: StepOutcome::Skipped,
            },
            error: None,
            tolerated: false,
        }
    }

    /// Creates the result of a step that a `cancel` stopped. It is no failure.
    pub(super) fn build_cancelled() -> Self {
        Self {
            record: StepRecord {
                outputs: StepOutputs::new(),
                outcome: StepOutcome::Cancelled,
                conclusion: StepOutcome::Cancelled,
            },
            error: None,
            tolerated: false,
        }
    }

    /// Creates the result of a step that ran, from its outputs or its failure.
    pub(super) fn from_result(
        result: Result<StepOutputs, SetupError>,
        tolerated: bool,
    ) -> Self {
        let (outputs, outcome, error) = match result {
            Err(SetupError::Cancelled) => return Self::build_cancelled(),
            Ok(outputs) => (outputs, StepOutcome::Success, None),
            Err(error) => {
                (StepOutputs::new(), StepOutcome::Failure, Some(error))
            }
        };
        let conclusion = if tolerated {
            StepOutcome::Success
        } else {
            outcome
        };
        Self {
            record: StepRecord {
                outputs,
                outcome,
                conclusion,
            },
            error,
            tolerated,
        }
    }

    /// Files the result under the step's id and decides whether the failure
    /// counts.
    pub(super) fn conclude_step(
        self,
        frame: &StepFrame,
        spec: &StepSpec,
        log: &mut RunLog,
    ) -> Result<(), SetupError> {
        if let Some(id) = spec.exposed_id() {
            super::SharedSetupState::lock_cell(&frame.steps)
                .insert(id.clone(), self.record);
        }
        match self.error {
            Some(error) if !self.tolerated => Err(error),
            Some(error) => {
                log.push_note(&format!("ignored: {error}"));
                Ok(())
            }
            None => Ok(()),
        }
    }
}

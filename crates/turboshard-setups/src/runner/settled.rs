//! How a step ended, and whether the failure counts.

use super::{StepFrame, StepOutputs};
use crate::SetupError;
use crate::runner::log::RunLog;
use crate::runner::record::{StepOutcome, StepRecord};
use crate::runner::spec::StepSpec;

/// A step's result, and the failure that may count against the setup.
pub(super) struct SettledStep {
    /// What `steps.<id>` reads.
    record: StepRecord,
    /// What failed, if anything.
    error: Option<SetupError>,
    /// Whether `continue-on-error` lets the failure pass.
    tolerated: bool,
}

impl SettledStep {
    /// A step that didn't run.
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

    /// A step that ran: its outputs, or its failure.
    pub(super) fn from_result(
        result: Result<StepOutputs, SetupError>,
        tolerated: bool,
    ) -> Self {
        let (outputs, outcome, error) = match result {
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

    /// Files the result under the step's id, and decides if the failure counts.
    pub(super) fn conclude_step(
        self,
        frame: &StepFrame,
        spec: &StepSpec,
        log: &mut RunLog,
    ) -> Result<(), SetupError> {
        if let Some(id) = &spec.id {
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

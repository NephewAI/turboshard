//! How a step ended, and whether the failure counts.

use super::{Frame, Outputs};
use crate::actions::setups::failure::RunError;
use crate::actions::setups::log::Log;
use crate::actions::setups::scope::{Outcome, StepRecord};
use crate::actions::setups::stepspec::StepSpec;

/// A step's result, and the failure that may count against the setup.
pub(super) struct Settled {
    /// What `steps.<id>` reads.
    record: StepRecord,
    /// What failed, if anything.
    error: Option<RunError>,
    /// Whether `continue-on-error` lets the failure pass.
    tolerated: bool,
}

impl Settled {
    /// A step that didn't run.
    pub(super) fn skipped() -> Self {
        Self {
            record: StepRecord {
                outputs: Outputs::new(),
                outcome: Outcome::Skipped,
                conclusion: Outcome::Skipped,
            },
            error: None,
            tolerated: false,
        }
    }

    /// A step that ran: its outputs, or its failure.
    pub(super) fn of(
        result: Result<Outputs, RunError>,
        tolerated: bool,
    ) -> Self {
        let (outputs, outcome, error) = match result {
            Ok(outputs) => (outputs, Outcome::Success, None),
            Err(error) => (Outputs::new(), Outcome::Failure, Some(error)),
        };
        let conclusion = if tolerated { Outcome::Success } else { outcome };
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
    pub(super) fn conclude(
        self,
        frame: &Frame,
        spec: &StepSpec,
        log: &mut Log,
    ) -> Result<(), RunError> {
        if let Some(id) = &spec.id {
            super::Shared::lock(&frame.steps).insert(id.clone(), self.record);
        }
        match self.error {
            Some(error) if !self.tolerated => Err(error),
            Some(error) => {
                log.note(&format!("ignored: {error}"));
                Ok(())
            }
            None => Ok(()),
        }
    }
}

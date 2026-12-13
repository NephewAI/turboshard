//! This module keeps the outputs of the steps at the top of a setup.

use super::{SetupRun, SharedSetupState, StepFrame, StepOutputs};
use crate::SetupError;

impl SetupRun {
    /// Adds the outputs of a passed step at the top of the setup to the
    /// setup's own, so that a later step wins over an earlier one.
    pub(super) fn keep_top_level_outputs(
        &self,
        frame: &StepFrame,
        result: &Result<StepOutputs, SetupError>,
    ) {
        let kept = result.iter().filter(|_| frame.action.is_none());
        kept.for_each(|outputs| {
            SharedSetupState::lock_cell(&self.scope)
                .own
                .outputs
                .extend(outputs.clone());
        });
    }
}

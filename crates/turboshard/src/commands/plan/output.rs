//! What the plan reports: outputs, summary, explanations and warnings.

mod outputs;
mod summary;

use std::io::Write;

use turboshard_plan::ShardPlan;

use super::error::PlanFailure;
use crate::actions::protocol::Protocol;

/// Whether the plan deferred to another run, which adds the `left` output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Deferred {
    /// `defer-to` was given.
    To,
    /// It wasn't.
    Nobody,
}

/// A plan, to report.
pub(super) struct Report<'a> {
    /// The plan.
    pub(super) plan: &'a ShardPlan,
    /// Whether it deferred.
    pub(super) deferred: Deferred,
}

impl Report<'_> {
    /// Writes the outputs and the summary, and warns about the plan's notes.
    pub(super) fn write<L: Write, F: Write>(
        &self,
        protocol: &mut Protocol<L, F>,
    ) -> Result<(), PlanFailure> {
        for note in &self.plan.notes {
            tracing::warn!("{note}");
        }
        self.outputs(protocol)?;
        protocol.append_summary(&self.summary())?;
        Ok(())
    }
}

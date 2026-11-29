//! What the plan reports: outputs, summary, explanations and warnings.

mod outputs;
mod summary;

use std::io::Write;

use turboshard_plan::{RunId, ShardPlan};

use super::error::PlanFailure;
use turboshard_setups::protocol::RunnerProtocol;

/// A plan, to report.
pub(super) struct Report<'a> {
    /// The plan.
    pub(super) plan: &'a ShardPlan,
    /// The run the plan deferred to, which adds the `left` output.
    pub(super) defer_to: Option<RunId>,
}

impl<'a> Report<'a> {
    /// A report of the plan, which deferred to `defer_to` if it did.
    pub(super) const fn new(
        plan: &'a ShardPlan,
        defer_to: Option<RunId>,
    ) -> Self {
        Self { plan, defer_to }
    }

    /// Explains in the log, writes the outputs and summary, warns of notes.
    pub(super) fn emit<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanFailure> {
        self.explain(log);
        for note in &self.plan.notes {
            tracing::warn!("{note}");
        }
        self.outputs(protocol)?;
        protocol.append_summary(&self.summary())?;
        Ok(())
    }
}

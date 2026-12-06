//! What the plan reports: outputs, summary, explanations and warnings.

mod action_outputs;
mod step_summary;

use std::io::Write;

use turboshard_plan::{RunId, ShardPlan};

use super::command_error::PlanCommandError;
use turboshard_setups::protocol::RunnerProtocol;

/// A plan, to report.
pub(super) struct PlanReport<'a> {
    /// The plan.
    pub(super) plan: &'a ShardPlan,
    /// The run the plan deferred to, which adds the `left` output.
    pub(super) defer_to: Option<RunId>,
}

impl<'a> PlanReport<'a> {
    /// A report of the plan, which deferred to `defer_to` if it did.
    pub(super) const fn new(
        plan: &'a ShardPlan,
        defer_to: Option<RunId>,
    ) -> Self {
        Self { plan, defer_to }
    }

    /// Explains in the log, writes the outputs and summary, warns of notes.
    pub(super) fn log_and_write_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> Result<(), PlanCommandError> {
        self.log_explanations(log);
        self.plan
            .notes
            .iter()
            .for_each(|note| tracing::warn!("{note}"));
        self.set_protocol_outputs(protocol)?;
        protocol.append_summary(&self.render_step_summary())?;
        Ok(())
    }
}

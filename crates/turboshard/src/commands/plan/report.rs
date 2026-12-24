//! The report of a finished plan: action outputs, step summary, explanations
//! and warnings.

mod action_outputs;
mod planned_list;
mod step_summary;

use std::io::Write;

use super::phase_timer::PhaseTimer;
use crate::logging::PHASE_TARGET;
use itertools::Itertools as _;
use std::collections::BTreeMap;
use turboshard_plan::{PlanLocation, RunId, ShardPlan};
use turboshard_setups::protocol::EntryName;

use turboshard_setups::protocol::RunnerProtocol;

/// A finished shard plan together with what the report needs to describe it.
pub(super) struct PlanReport<'a> {
    /// The shard plan that the report describes.
    pub(super) plan: &'a ShardPlan,
    /// The run the plan deferred to, or `None`; when set, the report adds the
    /// `left` output.
    pub(super) defer_to: Option<RunId>,
    /// Where the plan is stored, which the routed shards
    /// name so that a re-run of only the shard jobs finds it.
    pub(super) at: PlanLocation,
    /// The outputs that the plan hooks pass through, whose size counts toward
    /// the plan job's limit.
    pub(super) passed: &'a BTreeMap<EntryName, String>,
}

impl PlanReport<'_> {
    /// Logs the requested explanations and the planned tasks, warns about each
    /// plan note, then writes the action outputs and step summary.
    pub(super) fn log_and_write_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
        log: &mut impl Write,
    ) -> eyre::Result<()> {
        self.log_explanations(log);
        self.log_planned_tasks(log);
        self.plan
            .notes
            .iter()
            .for_each(|note| tracing::warn!("{note}"));
        let pools = self
            .plan
            .pools
            .iter()
            .map(|pool| format!("{} {}", pool.name, pool.shards.0))
            .join(", ");
        tracing::info!(target: PHASE_TARGET, "shards: {pools}");
        PhaseTimer::time_work("wrote the outputs", || {
            self.set_protocol_outputs(protocol)?;
            protocol.append_summary(&self.render_step_summary())?;
            Ok(())
        })
    }
}

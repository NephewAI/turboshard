//! The code that sets the `plan` command's action outputs.

use std::io::Write;

use indexmap::IndexMap;
use turboshard_plan::{JobGroup, RunnerCount};

use super::PlanReport;
use turboshard_setups::protocol::{ActionOutput, RunnerProtocol};

impl PlanReport<'_> {
    /// Sets the `matrices`, `counts`, `empty`, `tasks` and `seconds` outputs,
    /// and `left` when the plan deferred to a run.
    pub(super) fn set_protocol_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> eyre::Result<()> {
        let plan = self.plan;
        protocol.set_json(ActionOutput::Matrices, &plan.bounded_matrices()?)?;
        protocol
            .set_json(ActionOutput::Counts, &self.count_runners_by_group())?;
        self.set_total_outputs(protocol)?;
        if self.defer_to.is_some() {
            protocol.set_json(ActionOutput::Left, &plan.left_matrices()?)?;
        }
        Ok(())
    }

    /// Sets `empty`, `tasks` and `seconds` from the plan's totals.
    fn set_total_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> eyre::Result<()> {
        let tasks = self.plan.tasks.len();
        let empty = (tasks == 0).to_string();
        let mut set = |output, text: String| protocol.set_output(output, &text);
        set(ActionOutput::Empty, empty)?;
        set(ActionOutput::Tasks, tasks.to_string())?;
        set(
            ActionOutput::Seconds,
            self.sum_planned_seconds().to_string(),
        )?;
        Ok(())
    }

    /// Counts the shards of every job group.
    fn count_runners_by_group(&self) -> IndexMap<&JobGroup, RunnerCount> {
        let groups = self.plan.groups.iter();
        groups.map(|(group, sum)| (group, sum.shards)).collect()
    }

    /// Sums the planned seconds of every group.
    fn sum_planned_seconds(&self) -> u64 {
        let seconds = self.plan.groups.values().map(|sum| sum.planned_seconds);
        seconds.map(|each| each.as_secs()).sum()
    }
}

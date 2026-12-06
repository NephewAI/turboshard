//! The action's outputs.

use std::io::Write;

use indexmap::IndexMap;
use turboshard_plan::{DurationSeconds, JobGroup, RunnerCount};

use super::PlanReport;
use crate::commands::plan::command_error::PlanCommandError;
use turboshard_setups::protocol::{ActionOutput, RunnerProtocol};

impl PlanReport<'_> {
    /// Sets `matrices`, `counts`, `empty`, `tasks`, `seconds` and `left`.
    pub(super) fn set_protocol_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), PlanCommandError> {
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

    /// Sets `empty`, `tasks` and `seconds`.
    fn set_total_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), PlanCommandError> {
        let tasks = self.plan.tasks.len();
        let empty = if tasks == 0 { "true" } else { "false" };
        let mut set = |output, text: String| protocol.set_output(output, &text);
        set(ActionOutput::Empty, empty.to_owned())?;
        set(ActionOutput::Tasks, tasks.to_string())?;
        set(
            ActionOutput::Seconds,
            self.sum_planned_seconds().to_string(),
        )?;
        Ok(())
    }

    /// Shards per job group, every group listed.
    fn count_runners_by_group(&self) -> IndexMap<&JobGroup, RunnerCount> {
        let groups = self.plan.groups.iter();
        groups.map(|(group, sum)| (group, sum.shards)).collect()
    }

    /// The planned seconds of every group.
    fn sum_planned_seconds(&self) -> u64 {
        let seconds = self.plan.groups.values().map(|sum| sum.planned_seconds);
        seconds.map(|DurationSeconds(each)| u64::from(each)).sum()
    }
}

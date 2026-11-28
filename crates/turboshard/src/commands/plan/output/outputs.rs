//! The action's outputs.

use std::io::Write;

use indexmap::IndexMap;
use turboshard_plan::{DurationSeconds, JobGroup, RunnerCount};

use super::{Deferred, Report};
use crate::actions::protocol::{ActionOutput, OutputValue, Protocol};
use crate::commands::plan::error::PlanFailure;

impl Report<'_> {
    /// Sets `matrices`, `counts`, `empty`, `tasks`, `seconds` and `left`.
    pub(super) fn outputs<L: Write, F: Write>(
        &self,
        protocol: &mut Protocol<L, F>,
    ) -> Result<(), PlanFailure> {
        let plan = self.plan;
        protocol.set_json(ActionOutput::Matrices, &plan.bounded_matrices()?)?;
        protocol.set_json(ActionOutput::Counts, &self.counts())?;
        self.totals(protocol)?;
        if self.deferred == Deferred::To {
            protocol.set_json(ActionOutput::Left, &plan.left_matrices()?)?;
        }
        Ok(())
    }

    /// Sets `empty`, `tasks` and `seconds`.
    fn totals<L: Write, F: Write>(
        &self,
        protocol: &mut Protocol<L, F>,
    ) -> Result<(), PlanFailure> {
        let tasks = self.plan.tasks.len();
        let empty = if tasks == 0 { "true" } else { "false" };
        let mut set = |output, text: String| {
            protocol.set_output(output, &OutputValue::from(text))
        };
        set(ActionOutput::Empty, empty.to_owned())?;
        set(ActionOutput::Tasks, tasks.to_string())?;
        set(ActionOutput::Seconds, self.seconds().to_string())?;
        Ok(())
    }

    /// Shards per job group, every group listed.
    fn counts(&self) -> IndexMap<&JobGroup, RunnerCount> {
        let groups = self.plan.groups.iter();
        groups.map(|(group, sum)| (group, sum.shards)).collect()
    }

    /// The planned seconds of every group.
    fn seconds(&self) -> u64 {
        let seconds = self.plan.groups.values().map(|sum| sum.planned_seconds);
        seconds.map(|DurationSeconds(each)| u64::from(each)).sum()
    }
}

//! The code that sets the `plan` command's action outputs.

use std::collections::BTreeMap;
use std::io::Write;

use indexmap::IndexMap;
use turboshard_plan::{
    JobGroup, LeftOutput, OutputBytes, RoutedOutputs, RunnerCount,
};

use super::PlanReport;
use turboshard_setups::SetupError;
use turboshard_setups::protocol::{ActionOutput, EntryName, RunnerProtocol};

/// The small outputs of the plan job, rendered as the text that sets them:
/// `counts`, `empty`, `tasks` and `seconds`.
struct TotalOutputs(Vec<(ActionOutput, String)>);

impl TotalOutputs {
    /// Returns the size of these outputs and of the hooks' pass-through
    /// outputs together.
    fn measure_with(
        &self,
        passed: &BTreeMap<EntryName, String>,
    ) -> OutputBytes {
        let own = self.0.iter().map(|(output, text)| {
            OutputBytes::from_output(output.output_name(), text)
        });
        let hooks = passed.iter().map(|(name, value)| {
            OutputBytes::from_output(name.as_ref(), value)
        });
        own.chain(hooks).sum()
    }

    /// Sets each output.
    fn write_all<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
        self.0
            .iter()
            .try_for_each(|(output, text)| protocol.set_output(*output, text))
    }
}

impl PlanReport<'_> {
    /// Sets the `matrices`, `counts`, `empty`, `tasks` and `seconds` outputs,
    /// and `left` when the plan deferred to a run. It fails, before it sets
    /// any, when all of the plan job's outputs together would pass GitHub's
    /// limit.
    pub(super) fn set_protocol_outputs<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> eyre::Result<()> {
        let totals = self.render_totals()?;
        let others = totals.measure_with(self.passed);
        let left = self
            .defer_to
            .map_or(LeftOutput::Omitted, |_| LeftOutput::Written);
        let RoutedOutputs { matrices, left } =
            self.plan.route_outputs(self.attempt, left, others)?;
        protocol.set_json(ActionOutput::Matrices, &matrices)?;
        totals.write_all(protocol)?;
        Ok(left
            .map(|left| protocol.set_json(ActionOutput::Left, &left))
            .transpose()
            .map(|_| ())?)
    }

    /// Renders `counts`, `empty`, `tasks` and `seconds`.
    fn render_totals(&self) -> eyre::Result<TotalOutputs> {
        let tasks = self.plan.tasks.len();
        let counts = serde_json::to_string(&self.count_runners_by_group())?;
        let seconds = self.sum_planned_seconds();
        Ok(TotalOutputs(vec![
            (ActionOutput::Counts, counts),
            (ActionOutput::Empty, (tasks == 0).to_string()),
            (ActionOutput::Tasks, tasks.to_string()),
            (ActionOutput::Seconds, seconds.to_string()),
        ]))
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

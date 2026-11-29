//! The "Why this run failed" summary.

use std::io::Write;

use super::runner::RunnerLabels;
use super::{PlannedShard, TaskFailure};
use crate::commands::run::{FailedTasks, MarkdownTable, TableCell};
use turboshard_setups::protocol::{ProtocolError, RunnerProtocol};
use turboshard_turbo::cache::FailedList;

/// Every stored failure of the run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhyFailed(pub Vec<TaskFailure>);

impl WhyFailed {
    /// The failures in each shard's list, with the shard they ran in.
    #[must_use]
    pub fn gather_failed_tasks(
        shards: &[PlannedShard],
        lists: &[Option<FailedList>],
    ) -> Self {
        let mut found: Vec<TaskFailure> = shards
            .iter()
            .zip(lists)
            .flat_map(|(shard, list)| {
                let on = RunnerLabels(&shard.runs_on);
                let runner = format!("{} · {on}", shard.pool);
                let records = list.iter().flat_map(|list| &list.0);
                records.map(move |record| TaskFailure {
                    task: record.task.clone(),
                    shard: record.shard.clone(),
                    runner: runner.clone(),
                    error: record.error.clone(),
                })
            })
            .collect();
        found.sort_by(|a, b| (&a.task, &a.shard).cmp(&(&b.task, &b.shard)));
        Self(found)
    }

    /// The summary table, or why there is none.
    #[must_use]
    pub fn render_markdown(&self) -> String {
        let mut text = String::from("### Why this run failed\n\n");
        if self.0.is_empty() {
            text.push_str(concat!(
                "No failed tasks were stored: ",
                "a job timed out or broke before its tasks ran.\n",
            ));
            return text;
        }
        let mut table =
            MarkdownTable::new(&["Task", "Shard", "Runner", "First error"]);
        self.0.iter().for_each(|why| {
            table.push_row(vec![
                TableCell::from_code(&why.task.to_string()),
                TableCell::from_text(&why.shard.to_string()),
                TableCell::from_text(&why.runner),
                TableCell::from_text(&why.error),
            ]);
        });
        text.push_str(&table.to_string());
        text
    }

    /// An error annotation per task, the summary, and the `failed` output.
    pub fn publish_summary<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), ProtocolError> {
        let tasks = self.0.iter();
        let tasks = tasks.map(|why| (why.task.to_string(), why.error.clone()));
        let failed = FailedTasks(tasks.collect());
        failed.annotate_failed_tasks(protocol)?;
        protocol.append_summary(&self.render_markdown())?;
        failed.set_output(protocol)
    }
}

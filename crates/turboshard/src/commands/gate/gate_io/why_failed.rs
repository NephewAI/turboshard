//! The "Why this run failed" summary.

use std::io::Write;

use askama::Template;

use super::runner_labels::RunnerLabels;
use super::{PlannedShard, TaskFailure};
use crate::commands::run::{FailedTasks, MarkdownTable, TableCell};
use turboshard_setups::protocol::{ProtocolError, RunnerProtocol};
use turboshard_turbo::cache::FailedList;

/// The "Why this run failed" page: a table of failures, or why there is none.
#[derive(Template)]
#[template(path = "why_failed.md.askama", escape = "none")]
struct WhyFailedPage {
    /// One row per failure, when any was stored.
    table: Option<MarkdownTable>,
}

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
        let table = (!self.0.is_empty()).then(|| self.render_failure_table());
        WhyFailedPage { table }.to_string()
    }

    /// One row per stored failure.
    fn render_failure_table(&self) -> MarkdownTable {
        let mut table =
            MarkdownTable::new(&["Task", "Shard", "Runner", "First error"]);
        self.0.iter().for_each(|why| {
            table.push_row(vec![
                TableCell::from_code(&why.task.to_string()),
                TableCell::from(why.shard.to_string().as_str()),
                TableCell::from(why.runner.as_str()),
                TableCell::from(why.error.as_str()),
            ]);
        });
        table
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

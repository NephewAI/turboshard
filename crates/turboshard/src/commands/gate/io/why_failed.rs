//! The "Why this run failed" job summary, built from the failures that shards
//! stored.

use std::io::Write;
use turboshard_setups::SetupError;

use askama::Template;

use super::TaskFailure;
use crate::commands::run::{FailedTasks, MarkdownTable, TableCell};
use turboshard_plan::MatrixEntry;
use turboshard_setups::protocol::RunnerProtocol;
use turboshard_turbo::FailedRecord;

/// The template that renders the "Why this run failed" page: a table of
/// failures, or the reason there is none.
#[derive(Template)]
#[template(path = "why_failed.md.askama", escape = "none")]
struct WhyFailedPage {
    /// One row per failure, or `None` when no failure was stored.
    table: Option<MarkdownTable>,
}

/// # Run Failure Summary
///
/// Every failed task that the shards of this run stored, sorted by task and
/// shard.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhyFailed(pub Vec<TaskFailure>);

impl WhyFailed {
    /// # Gather Failed Tasks
    ///
    /// Pairs each shard with its list of failure records and returns every
    /// failure, sorted by task and shard.
    #[must_use]
    pub fn gather_failed_tasks(
        shards: &[MatrixEntry],
        lists: &[Vec<FailedRecord>],
    ) -> Self {
        let mut found: Vec<TaskFailure> = shards
            .iter()
            .zip(lists)
            .flat_map(|(shard, list)| {
                let on = &shard.runs_on;
                let name = &shard.name;
                let runner = format!("{} · {on}", shard.pool);
                let records = list.iter();
                records.map(move |record| TaskFailure {
                    task: record.task.clone(),
                    shard: name.clone(),
                    runner: runner.clone(),
                    error: record.error.clone(),
                })
            })
            .collect();
        found.sort_by(|a, b| (&a.task, &a.shard).cmp(&(&b.task, &b.shard)));
        Self(found)
    }

    /// # Render Failure Summary
    ///
    /// Renders the summary page, which holds a table when any failure exists.
    #[must_use]
    pub fn render_markdown(&self) -> String {
        let table = (!self.0.is_empty()).then(|| self.render_failure_table());
        WhyFailedPage { table }.to_string()
    }

    /// Builds a table with one row per stored failure.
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

    /// # Publish Failure Summary
    ///
    /// Writes an error annotation per failed task, appends the summary to the
    /// job summary and sets the `failed` output.
    pub fn publish_summary<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
        let tasks = self.0.iter();
        let tasks = tasks.map(|why| (why.task.to_string(), why.error.clone()));
        let failed = FailedTasks(tasks.collect());
        failed.annotate_failed_tasks(protocol)?;
        protocol.append_summary(&self.render_markdown())?;
        failed.set_output(protocol)
    }
}

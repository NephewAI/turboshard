//! The "Why this run failed" summary.

use std::io::Write;

use super::runner::Runner;
use super::{PlannedShard, Why};
use crate::commands::run::{Cell, FailedTasks, Table};
use turboshard_setups::protocol::{ProtocolError, RunnerProtocol};
use turboshard_turbo::cache::FailedList;

/// Every stored failure of the run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhyFailed(pub Vec<Why>);

impl WhyFailed {
    /// The failures in each shard's list, with the shard they ran in.
    #[must_use]
    pub fn gather(
        shards: &[PlannedShard],
        lists: &[Option<FailedList>],
    ) -> Self {
        let mut found: Vec<Why> = shards
            .iter()
            .zip(lists)
            .flat_map(|(shard, list)| {
                let on = Runner(&shard.runs_on);
                let runner = format!("{} · {on}", shard.pool);
                let records = list.iter().flat_map(|list| &list.0);
                records.map(move |record| Why {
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
    pub fn markdown(&self) -> String {
        let mut text = String::from("### Why this run failed\n\n");
        if self.0.is_empty() {
            text.push_str(concat!(
                "No failed tasks were stored: ",
                "a job timed out or broke before its tasks ran.\n",
            ));
            return text;
        }
        let mut table = Table::new(&["Task", "Shard", "Runner", "First error"]);
        for why in &self.0 {
            table.push(vec![
                Cell::code(&why.task.to_string()),
                Cell::text(&why.shard.to_string()),
                Cell::text(&why.runner),
                Cell::text(&why.error),
            ]);
        }
        text.push_str(&table.to_string());
        text
    }

    /// An error annotation per task, the summary, and the `failed` output.
    pub fn publish<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), ProtocolError> {
        let tasks = self.0.iter();
        let tasks = tasks.map(|why| (why.task.to_string(), why.error.clone()));
        let failed = FailedTasks(tasks.collect());
        failed.annotate(protocol)?;
        protocol.append_summary(&self.markdown())?;
        failed.set_output(protocol)
    }
}

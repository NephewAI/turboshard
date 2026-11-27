//! The "Why this run failed" summary.

use std::io::Write;

use super::runner::Runner;
use super::{PlannedShard, Why};
use crate::actions::protocol::{
    ActionOutput, Annotation, Level, Markdown, Message, OutputValue, Protocol,
    ProtocolError, Title,
};
use crate::commands::run::{Cell, Table};
use crate::turbo::cache::{FailedList, FailedRecord};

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
        let mut found = Vec::new();
        for (shard, list) in shards.iter().zip(lists) {
            let on = Runner(&shard.runs_on);
            let runner = format!("{} · {on}", shard.pool);
            let records = list.iter().flat_map(|list| &list.0);
            found.extend(records.map(|record: &FailedRecord| Why {
                task: record.task.clone(),
                shard: record.shard.clone(),
                runner: Message::from(runner.clone()),
                error: record.error.clone(),
            }));
        }
        found.sort_by(|a, b| (&a.task, &a.shard).cmp(&(&b.task, &b.shard)));
        Self(found)
    }

    /// The summary table, or why there is none.
    #[must_use]
    pub fn markdown(&self) -> Markdown {
        let mut text = String::from("### Why this run failed\n\n");
        if self.0.is_empty() {
            text.push_str(concat!(
                "No failed tasks were stored: ",
                "a job timed out or broke before its tasks ran.\n",
            ));
            return Markdown::from(text);
        }
        let mut table = Table::new(&["Task", "Shard", "Runner", "First error"]);
        for why in &self.0 {
            table.push(vec![
                Cell::code(&why.task.to_string()),
                Cell::text(&why.shard.to_string()),
                Cell::text(why.runner.as_ref()),
                Cell::text(why.error.as_ref()),
            ]);
        }
        text.push_str(&table.to_string());
        Markdown::from(text)
    }

    /// An error annotation per task, the summary, and the `failed` output.
    pub fn publish<L: Write, F: Write>(
        &self,
        protocol: &mut Protocol<L, F>,
    ) -> Result<(), ProtocolError> {
        for why in &self.0 {
            let message = if why.error.as_ref().is_empty() {
                why.task.to_string()
            } else {
                format!("{}: {}", why.task, why.error)
            };
            let annotation = Annotation::new(Message::from(message))
                .titled(Title::from("Failed task"));
            protocol.annotate(Level::Error, &annotation)?;
        }
        protocol.append_summary(&self.markdown())?;
        let ids: Vec<String> =
            self.0.iter().map(|why| why.task.to_string()).collect();
        let value = OutputValue::from(ids.join(" "));
        protocol.set_output(ActionOutput::Failed, &value)
    }
}

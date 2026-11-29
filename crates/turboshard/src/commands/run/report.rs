//! What a shard tells the runner: annotations, summary and output.

use std::fmt::Write as _;
use std::io::Write;
use std::time::Duration;

use turboshard_plan::ShardName;

use super::failed_tasks::FailedTasks;
use super::log::stamp_of;
use super::table::{Cell, Table};
use turboshard_setups::SetupFailed;
use turboshard_setups::SetupTiming;
use turboshard_setups::protocol::{
    AnnotationLevel, ProtocolError, RunAnnotation, RunnerProtocol,
};
use turboshard_turbo::summary::SummaryTask;

/// What the shard found, for the runner.
#[derive(Debug, Clone, Copy)]
pub struct ShardReport<'a> {
    /// The shard's name.
    pub shard: &'a ShardName,
    /// Its failed tasks.
    pub failed: &'a [SummaryTask],
    /// The setup that failed, if one did.
    pub setup: Option<&'a SetupFailed>,
    /// When each setup started and was ready.
    pub timings: &'a [SetupTiming],
}

impl ShardReport<'_> {
    /// An annotation per failed task and setup, the summary, the output.
    pub fn publish<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), ProtocolError> {
        let failed = self.failed_tasks();
        failed.annotate(protocol)?;
        if let Some(setup) = self.setup {
            let message = setup.to_string();
            let title = String::from("Failed setup");
            let annotation = RunAnnotation::new(message).with_title(title);
            protocol.write_annotation(AnnotationLevel::Error, &annotation)?;
        }
        if let Some(summary) = self.summary() {
            protocol.append_summary(&summary)?;
        }
        failed.set_output(protocol)
    }

    /// The failed tasks, each with its error or exit code.
    fn failed_tasks(&self) -> FailedTasks {
        let tasks = self.failed.iter();
        let said =
            |task: &SummaryTask| (task.task_id.to_string(), Self::reason(task));
        FailedTasks(tasks.map(said).collect())
    }

    /// The task's error, else its exit code.
    fn reason(task: &SummaryTask) -> String {
        Some(task.error_line().clone())
            .filter(|line| !line.is_empty())
            .or_else(|| {
                task.exit_status().map(|code| format!("exit {}", code.0))
            })
            .unwrap_or_else(|| "failed".to_owned())
    }

    /// The failure table and the setup times, when there is anything to show.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let mut text = String::new();
        if !self.failed.is_empty() {
            write!(text, "### Failed tasks in {}\n\n", self.shard).ok();
            text.push_str(&self.failures().to_string());
        }
        if let Some(setup) = self.setup {
            write!(text, "\n{}\n", Cell::text(&setup.to_string())).ok();
        }
        if !self.timings.is_empty() {
            text.push_str("\n### Setups\n\n");
            text.push_str(&self.times().to_string());
        }
        (!text.is_empty()).then_some(text)
    }

    /// One row per failed task.
    fn failures(&self) -> Table {
        let mut table = Table::new(&["Task", "Exit", "First error"]);
        for task in self.failed {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |c| c.0.to_string());
            table.push(vec![
                Cell::code(&task.task_id.to_string()),
                Cell::text(&exit),
                Cell::text(task.error_line().as_ref()),
            ]);
        }
        table
    }

    /// One row per setup: when it started and when it was ready.
    fn times(&self) -> Table {
        let mut table = Table::new(&["Setup", "Started", "Ready"]);
        for timing in self.timings {
            let at = |ms: u64| stamp_of(Duration::from_millis(ms));
            table.push(vec![
                Cell::code(&timing.capability.to_string()),
                Cell::text(at(timing.started.0).trim()),
                Cell::text(at(timing.ready.0).trim()),
            ]);
        }
        table
    }
}

#[cfg(test)]
mod tests;

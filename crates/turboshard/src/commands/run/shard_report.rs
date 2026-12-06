//! What a shard tells the runner: annotations, summary and output.

use std::io::Write;
use std::time::Duration;

use askama::Template;
use turboshard_plan::ShardName;

use super::failed_tasks::FailedTasks;
use super::run_log::stamp_of;
use super::markdown_table::{MarkdownTable, TableCell};
use turboshard_setups::FailedSetupError;
use turboshard_setups::SetupTiming;
use turboshard_setups::StepOutput;
use turboshard_setups::protocol::{
    AnnotationLevel, ProtocolError, RunAnnotation, RunnerProtocol,
};
use turboshard_turbo::summary::SummaryTask;

/// The runner summary of one shard: failures, a failed setup and setup times.
#[derive(Template)]
#[template(path = "shard_summary.md.askama", escape = "none")]
struct ShardSummary<'a> {
    /// The shard's name.
    shard: &'a ShardName,
    /// The failed tasks, when any failed.
    failures: Option<MarkdownTable>,
    /// The failed setup's message, when one failed.
    setup: Option<TableCell>,
    /// The setup times, when any setup ran.
    timings: Option<MarkdownTable>,
}

/// What the shard found, for the runner.
#[derive(Debug, Clone, Copy)]
pub struct ShardReport<'a> {
    /// The shard's name.
    pub shard: &'a ShardName,
    /// Its failed tasks.
    pub failed: &'a [SummaryTask],
    /// The setup that failed, if one did.
    pub setup: Option<&'a FailedSetupError>,
    /// When each setup started and was ready.
    pub timings: &'a [SetupTiming],
    /// Every setup step's output, named `<step-id>-<name>`.
    pub outputs: &'a [StepOutput],
}

impl ShardReport<'_> {
    /// An annotation per failed task and setup, the summary, the outputs.
    pub fn write_failure_report<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), ProtocolError> {
        let failed = self.failed_tasks();
        failed.annotate_failed_tasks(protocol)?;
        if let Some(setup) = self.setup {
            let message = setup.to_string();
            let title = String::from("Failed setup");
            let annotation = RunAnnotation::new(message).with_title(title);
            protocol.write_annotation(AnnotationLevel::Error, &annotation)?;
        }
        if let Some(summary) = self.render_summary() {
            protocol.append_summary(&summary)?;
        }
        failed.set_output(protocol)?;
        self.outputs.iter().try_for_each(|output| {
            protocol.set_named_output(&output.name, &output.value)
        })
    }

    /// The failed tasks, each with its error or exit code.
    fn failed_tasks(&self) -> FailedTasks {
        let tasks = self.failed.iter();
        let said = |task: &SummaryTask| {
            (task.task_id.to_string(), Self::describe_failure(task))
        };
        FailedTasks(tasks.map(said).collect())
    }

    /// The task's error, else its exit code.
    fn describe_failure(task: &SummaryTask) -> String {
        Some(task.error_line().clone())
            .filter(|line| !line.is_empty())
            .or_else(|| {
                task.exit_status().map(|code| format!("exit {}", code.0))
            })
            .unwrap_or_else(|| "failed".to_owned())
    }

    /// The failure table and the setup times, when there is anything to show.
    #[must_use]
    pub fn render_summary(&self) -> Option<String> {
        let summary = ShardSummary {
            shard: self.shard,
            failures: (!self.failed.is_empty())
                .then(|| self.render_failure_table()),
            setup: self
                .setup
                .map(|setup| TableCell::from_text(&setup.to_string())),
            timings: (!self.timings.is_empty())
                .then(|| self.render_setup_times()),
        };
        let text = summary.to_string();
        (!text.is_empty()).then_some(text)
    }

    /// One row per failed task.
    fn render_failure_table(&self) -> MarkdownTable {
        let mut table = MarkdownTable::new(&["Task", "Exit", "First error"]);
        for task in self.failed {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |c| c.0.to_string());
            table.push_row(vec![
                TableCell::from_code(&task.task_id.to_string()),
                TableCell::from_text(&exit),
                TableCell::from_text(task.error_line().as_ref()),
            ]);
        }
        table
    }

    /// One row per setup: when it started and when it was ready.
    fn render_setup_times(&self) -> MarkdownTable {
        let mut table = MarkdownTable::new(&["Setup", "Started", "Ready"]);
        for timing in self.timings {
            let at = |ms: u64| stamp_of(Duration::from_millis(ms));
            table.push_row(vec![
                TableCell::from_code(&timing.capability.to_string()),
                TableCell::from_text(at(timing.started.0).trim()),
                TableCell::from_text(at(timing.ready.0).trim()),
            ]);
        }
        table
    }
}

#[cfg(test)]
mod tests;

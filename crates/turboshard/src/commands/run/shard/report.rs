//! The report a shard gives the runner: annotations, job summary and outputs.

use std::io::Write;
use turboshard_setups::SetupError;

use askama::Template;
use turboshard_plan::ShardName;

use crate::commands::run::FailedTasks;
use crate::commands::run::log::format_stamp;
use crate::commands::run::markdown_table::{MarkdownTable, TableCell};
use turboshard_setups::FailedSetupError;
use turboshard_setups::StepOutput;
use turboshard_setups::protocol::{
    AnnotationLevel, RunAnnotation, RunnerProtocol,
};
use turboshard_setups::{SetupTiming, SetupVerdict};
use turboshard_turbo::SummaryTask;

/// The template of one shard's job summary: failures, a failed setup and setup
/// times.
#[derive(Template)]
#[template(path = "shard_summary.md.askama", escape = "none")]
struct ShardSummary<'a> {
    /// The name of the shard.
    shard: &'a ShardName,
    /// The table of failed tasks, or `None` when none failed.
    failures: Option<MarkdownTable>,
    /// The message of the failed setup, or `None` when no setup failed.
    setup: Option<TableCell>,
    /// The table of setup times, or `None` when no setup ran.
    timings: Option<MarkdownTable>,
}

/// # Shard Report
///
/// What one shard found, ready to be written to the runner as annotations, a
/// job summary and outputs.
#[derive(Debug, Clone, Copy)]
pub struct ShardReport<'a> {
    /// The name of the shard.
    pub shard: &'a ShardName,
    /// The tasks that failed in the shard.
    pub failed: &'a [SummaryTask],
    /// The setup that failed, or `None` when every setup succeeded.
    pub setup: Option<&'a FailedSetupError>,
    /// The times at which each setup started and became ready.
    pub timings: &'a [SetupTiming],
    /// The output of every setup step, named `<step-id>-<name>`.
    pub outputs: &'a [StepOutput],
}

impl ShardReport<'_> {
    /// # Write Shard Failure Report
    ///
    /// Writes an error annotation per failed task and failed setup, appends the
    /// summary and sets the `failed` and setup step outputs.
    pub fn write_failure_report<L: Write, F: Write>(
        &self,
        protocol: &mut RunnerProtocol<L, F>,
    ) -> Result<(), SetupError> {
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

    /// Lists the failed tasks, each with its first error line or its exit code.
    fn failed_tasks(&self) -> FailedTasks {
        let tasks = self.failed.iter();
        let said = |task: &SummaryTask| {
            (task.task_id.to_string(), Self::describe_failure(task))
        };
        FailedTasks(tasks.map(said).collect())
    }

    /// Describes a failure by the task's first error line, else by its exit
    /// code, else as `failed`.
    fn describe_failure(task: &SummaryTask) -> String {
        Some(task.error_line().clone())
            .filter(|line| !line.is_empty())
            .or_else(|| {
                task.exit_status().map(|code| format!("exit {}", code.0))
            })
            .unwrap_or_else(|| "failed".to_owned())
    }

    /// # Render Shard Summary
    ///
    /// Renders the failure table and the setup times, or returns `None` when
    /// there is nothing to show.
    #[must_use]
    pub fn render_summary(&self) -> Option<String> {
        let summary = ShardSummary {
            shard: self.shard,
            failures: (!self.failed.is_empty())
                .then(|| self.render_failure_table()),
            setup: self
                .setup
                .map(|setup| TableCell::from(setup.to_string().as_str())),
            timings: (!self.timings.is_empty())
                .then(|| self.render_setup_times()),
        };
        let text = summary.to_string();
        (!text.is_empty()).then_some(text)
    }

    /// Builds a table with one row per failed task.
    fn render_failure_table(&self) -> MarkdownTable {
        let mut table = MarkdownTable::new(&["Task", "Exit", "First error"]);
        for task in self.failed {
            let exit = task
                .exit_status()
                .map_or_else(String::new, |c| c.0.to_string());
            table.push_row(vec![
                TableCell::from_code(&task.task_id.to_string()),
                TableCell::from(exit.as_str()),
                TableCell::from(task.error_line().as_ref()),
            ]);
        }
        table
    }

    /// Builds a table with one row per setup, showing when it started, when it
    /// ended and how.
    fn render_setup_times(&self) -> MarkdownTable {
        let mut table =
            MarkdownTable::new(&["Setup", "Started", "Ended", "Result"]);
        for timing in self.timings {
            table.push_row(vec![
                TableCell::from_code(&timing.capability.to_string()),
                TableCell::from(format_stamp(timing.started).trim()),
                TableCell::from(format_stamp(timing.ended).trim()),
                TableCell::from(match timing.verdict {
                    SetupVerdict::Ready => "ready",
                    SetupVerdict::Failed => "failed",
                }),
            ]);
        }
        table
    }
}

#[cfg(test)]
mod report_tests;

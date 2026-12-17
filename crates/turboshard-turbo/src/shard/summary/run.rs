//! The model of a turbo run summary file: its tasks, how each executed and
//! which failed.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use super::TaskExitCode;
use crate::trace::{RecordedTrace, TaskBasis};

/// # Turbo Run Summary
///
/// The parts of a turbo run summary file that turboshard reads.
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawSummary")]
pub struct RunSummary {
    /// Every task of the run.
    pub tasks: Vec<SummaryTask>,
    /// What each task runs, for the tasks whose entry gives a command.
    bases: BTreeMap<TaskKey, TaskBasis>,
}

/// A run summary file as it is written, before its tasks split into what
/// turboshard keeps.
#[derive(Deserialize)]
struct RawSummary {
    /// Every task of the run.
    tasks: Vec<RawTask>,
}

/// One task of a run summary file as it is written.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTask {
    /// The task's id.
    task_id: TaskKey,
    /// The task's hash.
    hash: Option<TaskHash>,
    /// How the task ran.
    execution: Option<TaskExecution>,
    /// The task's command text.
    command: Option<String>,
    /// The task's resolved definition in `turbo.json`.
    resolved_task_definition: Option<serde_json::Value>,
}

impl From<RawSummary> for RunSummary {
    fn from(raw: RawSummary) -> Self {
        let bases = raw
            .tasks
            .iter()
            .filter_map(|task| {
                let basis = TaskBasis {
                    command: task.command.clone()?,
                    definition: task
                        .resolved_task_definition
                        .as_ref()?
                        .to_string(),
                };
                Some((task.task_id.clone(), basis))
            })
            .collect();
        let tasks = raw
            .tasks
            .into_iter()
            .map(|task| SummaryTask {
                task_id: task.task_id,
                hash: task.hash,
                execution: task.execution,
            })
            .collect();
        Self { tasks, bases }
    }
}

/// # Summary Task
///
/// One task of the run summary file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct SummaryTask {
    /// The task's id, as `package#task`.
    pub task_id: TaskKey,
    /// The hash that turbo computed for the task; `None` when it has none.
    pub hash: Option<TaskHash>,
    /// How the task ran; `None` when turbo recorded no execution.
    pub execution: Option<TaskExecution>,
}

/// # Task Execution
///
/// How a task ran, as the run summary records it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct TaskExecution {
    /// The exit code, when the task ran to one.
    pub exit_code: Option<TaskExitCode>,
    /// The reason the task never ran or was killed, when there is one.
    pub error: Option<String>,
}

impl RunSummary {
    /// # Complete Recorded Traces
    ///
    /// Adds what the summary says of each trace's task: its hash, and the
    /// command and definition its weak key comes from.
    #[must_use]
    pub fn complete_traces(
        &self,
        recorded: Vec<RecordedTrace>,
    ) -> Vec<RecordedTrace> {
        recorded
            .into_iter()
            .map(|trace| {
                let task = trace.trace.identity.task.clone();
                let hash = self
                    .tasks
                    .iter()
                    .find(|summary| summary.task_id == task)
                    .and_then(|summary| summary.hash.clone());
                trace.complete_identity(hash, self.bases.get(&task))
            })
            .collect()
    }

    /// # Failed Summary Tasks
    ///
    /// Returns the tasks that failed, ordered by task id.
    #[must_use]
    pub fn failed_tasks(&self) -> Vec<SummaryTask> {
        let mut failed: Vec<_> = self
            .tasks
            .iter()
            .filter(|task| task.has_failed())
            .cloned()
            .collect();
        failed.sort_by(|a, b| a.task_id.cmp(&b.task_id));
        failed
    }
}

impl SummaryTask {
    /// # Task Failed
    ///
    /// Reports whether the task failed, which includes one that never started.
    #[must_use]
    pub fn has_failed(&self) -> bool {
        self.execution
            .as_ref()
            .is_some_and(|run| run.exit_code != Some(TaskExitCode(0)))
    }

    /// # Task Exit Status
    ///
    /// Returns the exit code, when the task ran to one.
    #[must_use]
    pub fn exit_status(&self) -> Option<TaskExitCode> {
        self.execution.as_ref().and_then(|run| run.exit_code)
    }

    /// # Task Error Line
    ///
    /// Returns the reason the task failed, or an empty string when turbo gave
    /// none.
    #[must_use]
    pub fn error_line(&self) -> String {
        self.execution
            .as_ref()
            .and_then(|run| run.error.clone())
            .unwrap_or_default()
    }
}

//! A run summary file and the tasks in it.

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use super::TaskExitCode;

/// A turbo run summary file.
#[derive(Debug, Clone, Deserialize)]
pub struct RunSummary {
    /// Every task of the run.
    pub tasks: Vec<SummaryTask>,
}

/// One task of the summary file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct SummaryTask {
    /// The task id.
    pub task_id: TaskKey,
    /// Turbo's hash for it.
    pub hash: Option<TaskHash>,
    /// How it ran.
    pub execution: Option<TaskExecution>,
}

/// How a task ran.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "camelCase")]
pub struct TaskExecution {
    /// Its exit code, when it ran to one.
    pub exit_code: Option<TaskExitCode>,
    /// Why it never ran, or was killed.
    pub error: Option<String>,
}

impl RunSummary {
    /// The failed tasks, by id.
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
    /// Whether the task failed, including one that never started.
    #[must_use]
    pub fn has_failed(&self) -> bool {
        self.execution
            .as_ref()
            .is_some_and(|run| run.exit_code != Some(TaskExitCode(0)))
    }

    /// Its exit code, when it ran to one.
    #[must_use]
    pub fn exit_status(&self) -> Option<TaskExitCode> {
        self.execution.as_ref().and_then(|run| run.exit_code)
    }

    /// Why it failed, or nothing when turbo gave no reason.
    #[must_use]
    pub fn error_line(&self) -> String {
        self.execution
            .as_ref()
            .and_then(|run| run.error.clone())
            .unwrap_or_default()
    }
}

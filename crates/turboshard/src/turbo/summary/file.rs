//! A summary file.

use std::path::Path;

use serde::Deserialize;

use super::failed_task::FailedTask;
use super::task::SummaryTask;

/// A summary file.
#[derive(Debug, Clone, Deserialize)]
pub struct Summary {
    /// Every task of the run.
    pub tasks: Vec<SummaryTask>,
}

impl Summary {
    /// The failed tasks, by id.
    #[must_use]
    pub fn failed(&self, root: &Path) -> Vec<FailedTask> {
        let mut failed: Vec<FailedTask> = self
            .tasks
            .iter()
            .filter(|task| task.failed())
            .map(|task| FailedTask {
                task: task.task_id.clone(),
                hash: task.hash.clone(),
                exit: task.execution.as_ref().and_then(|run| run.exit_code),
                error: task.error_line(root),
            })
            .collect();
        failed.sort_by(|a, b| a.task.cmp(&b.task));
        failed
    }
}

//! A run summary file as turbo writes it, before it splits into what
//! turboshard keeps.

use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use super::{RunSummary, SummaryTask, TaskExecution, TaskHashing};
use crate::trace::TaskBasis;

/// A run summary file as it is written.
#[derive(Deserialize)]
pub(super) struct RawSummary {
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
    /// What the summary records about how turbo hashed the task.
    #[serde(flatten)]
    hashing: TaskHashing,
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
                hashing: task
                    .hashing
                    .with_definition(task.resolved_task_definition),
            })
            .collect();
        Self { tasks, bases }
    }
}

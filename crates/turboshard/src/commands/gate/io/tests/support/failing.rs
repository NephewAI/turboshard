//! A failed task as the stored lists give it.

use bolero_generator::TypeGenerator;
use turboshard_plan::{ShardName, TaskKey};

use crate::commands::gate::io::TaskFailure;
use turboshard_setups::protocol::{AnnotationLevel, RunAnnotation};

/// A failed task, its shard and its first error line.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FailingTask {
    /// The task.
    task: TaskKey,
    /// The shard it ran in.
    shard: ShardName,
    /// Its first error line, possibly empty.
    error: String,
}

impl FailingTask {
    /// The failure as the gate holds it.
    pub(crate) fn explain_task_failure(&self) -> TaskFailure {
        TaskFailure {
            task: self.task.clone(),
            shard: self.shard.clone(),
            runner: String::from("pool · ubuntu"),
            error: self.error.clone(),
        }
    }

    /// The log line that annotates the failure.
    pub(crate) fn error_line(&self) -> String {
        let message = if self.error.is_empty() {
            self.task.to_string()
        } else {
            format!("{}: {}", self.task, self.error)
        };
        let annotation =
            RunAnnotation::new(message).with_title(String::from("Failed task"));
        format!("{}\n", annotation.render_command(AnnotationLevel::Error))
    }
}

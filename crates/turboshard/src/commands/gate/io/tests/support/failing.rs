//! A failed task as the stored lists give it.

use bolero_generator::TypeGenerator;
use turboshard_plan::{ShardName, TaskKey};

use crate::actions::protocol::{
    Annotation, Level, Message, Title, WorkflowCommand,
};
use crate::commands::gate::Why;
use crate::turbo::cache::ErrorLine;

/// A failed task, its shard and its first error line.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Failing {
    /// The task.
    task: TaskKey,
    /// The shard it ran in.
    shard: ShardName,
    /// Its first error line, possibly empty.
    error: ErrorLine,
}

impl Failing {
    /// The failure as the gate holds it.
    pub(crate) fn why(&self) -> Why {
        Why {
            task: self.task.clone(),
            shard: self.shard.clone(),
            runner: Message::from("pool · ubuntu"),
            error: self.error.clone(),
        }
    }

    /// The log line that annotates the failure.
    pub(crate) fn line(&self) -> String {
        let message = if self.error.as_ref().is_empty() {
            self.task.to_string()
        } else {
            format!("{}: {}", self.task, self.error)
        };
        let annotation = Annotation::new(Message::from(message))
            .titled(Title::from("Failed task"));
        format!(
            "{}\n",
            WorkflowCommand::Annotation(Level::Error, annotation)
        )
    }
}

//! One failed task, with where it ran.

use turboshard_plan::{ShardName, TaskKey};

/// A failed task, with where it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFailure {
    /// The task.
    pub task: TaskKey,
    /// The shard.
    pub shard: ShardName,
    /// The pool and `runs-on` of the shard.
    pub runner: String,
    /// The first error line.
    pub error: String,
}

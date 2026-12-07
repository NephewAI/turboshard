//! The record of one failed task together with the shard and runner it ran on.

use turboshard_plan::{ShardName, TaskKey};

/// # Task Failure
///
/// One failed task together with the shard and runner it ran on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFailure {
    /// The identifier of the failed task.
    pub task: TaskKey,
    /// The name of the shard the task ran in.
    pub shard: ShardName,
    /// The shard's runner pool and its `runs-on` label, joined by a dot.
    pub runner: String,
    /// The first error line the task printed.
    pub error: String,
}

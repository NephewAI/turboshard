//! One failed task, with where it ran.

use turboshard_plan::{ShardName, TaskKey};

use crate::actions::protocol::Message;
use crate::turbo::cache::ErrorLine;

/// A failed task, with where it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Why {
    /// The task.
    pub task: TaskKey,
    /// The shard.
    pub shard: ShardName,
    /// The pool and `runs-on` of the shard.
    pub runner: Message,
    /// The first error line.
    pub error: ErrorLine,
}

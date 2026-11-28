//! One failed task of a shard.

use bolero_generator::TypeGenerator;
use serde::Serialize;
use turboshard_plan::{ShardName, TaskHash, TaskKey};

use super::{ErrorLine, ExitStatus, RecordVersion};

/// One failed task, as the shard's run summary and log tell it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TypeGenerator,
)]
pub struct FailedRecord {
    /// The record's format version.
    pub version: RecordVersion,
    /// The task.
    pub task: TaskKey,
    /// Its hash, when turbo had one.
    pub hash: Option<TaskHash>,
    /// The shard.
    pub shard: ShardName,
    /// The first error line of its log.
    pub error: ErrorLine,
    /// Its exit code, when it ran.
    pub exit: Option<ExitStatus>,
}

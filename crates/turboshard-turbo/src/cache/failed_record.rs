//! One failed task of a shard.

use bolero_generator::TypeGenerator;
use serde::Serialize;
use turboshard_plan::TaskKey;

/// One failed task, as the shard's run summary and log tell it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TypeGenerator,
)]
pub struct FailedRecord {
    /// The task.
    pub task: TaskKey,
    /// The first error line of its log.
    pub error: String,
}

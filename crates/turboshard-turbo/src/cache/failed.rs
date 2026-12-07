//! The record of one task that failed in a shard.

use bolero_generator::TypeGenerator;
use serde::Serialize;
use turboshard_plan::TaskKey;

/// # Failed Task Record
///
/// One task that failed in a shard, as the shard's run summary and log report
/// it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TypeGenerator,
)]
pub struct FailedRecord {
    /// The task that failed.
    pub task: TaskKey,
    /// The first error line of the task's log.
    pub error: String,
}

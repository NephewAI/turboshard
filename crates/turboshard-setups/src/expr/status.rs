//! How the job is doing, for `success()` and friends.

use serde::{Deserialize, Serialize};

/// How the shard or the steps so far are doing, for `success()` and friends.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ConditionStatus {
    /// Nothing has failed.
    Success,
    /// Something failed.
    Failure,
    /// The run was cancelled.
    Cancelled,
}

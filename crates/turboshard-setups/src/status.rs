//! How a shard went, and when its setups ran.

use turboshard_plan::{CapName, DurationMillis};

use super::expr::ConditionStatus;

/// How the shard went, which decides each post step's `post-if`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShardStatus {
    /// Every task passed.
    Success,
    /// A task or setup failed.
    Failure,
    /// The job was cancelled.
    Cancelled,
}

/// When a setup started running and when it was ready, from the shard's start.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SetupTiming {
    /// The capability.
    pub capability: CapName,
    /// When its steps began, after the setups it waited for.
    pub started: DurationMillis,
    /// When it finished, well or not.
    pub ready: DurationMillis,
}

impl From<ShardStatus> for ConditionStatus {
    fn from(status: ShardStatus) -> Self {
        match status {
            ShardStatus::Success => Self::Success,
            ShardStatus::Failure => Self::Failure,
            ShardStatus::Cancelled => Self::Cancelled,
        }
    }
}

//! How a shard went, which decides each post step's `post-if`.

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

impl From<ShardStatus> for ConditionStatus {
    fn from(status: ShardStatus) -> Self {
        match status {
            ShardStatus::Success => Self::Success,
            ShardStatus::Failure => Self::Failure,
            ShardStatus::Cancelled => Self::Cancelled,
        }
    }
}

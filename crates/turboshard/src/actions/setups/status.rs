//! How a shard went, and when its setups ran.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use turboshard_plan::{CapName, DurationMillis};

use super::expr::Status;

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
pub struct Timing {
    /// The capability.
    pub capability: CapName,
    /// When its steps began, after the setups it waited for.
    pub started: DurationMillis,
    /// When it finished, well or not.
    pub ready: DurationMillis,
}

/// When each setup started and finished, shared with their tasks.
pub(super) type Timings = Arc<Mutex<BTreeMap<CapName, Timing>>>;

impl From<ShardStatus> for Status {
    fn from(status: ShardStatus) -> Self {
        match status {
            ShardStatus::Success => Self::Success,
            ShardStatus::Failure => Self::Failure,
            ShardStatus::Cancelled => Self::Cancelled,
        }
    }
}

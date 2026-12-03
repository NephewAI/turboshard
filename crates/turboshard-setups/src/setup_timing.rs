//! When a setup ran, from the shard's start.

use turboshard_plan::{CapName, DurationMillis};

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

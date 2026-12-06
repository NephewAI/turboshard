//! When a setup ran, from the shard's start.

use std::time::Duration;

use turboshard_plan::CapName;

/// When a setup started running and when it was ready, from the shard's start.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SetupTiming {
    /// The capability.
    pub capability: CapName,
    /// When its steps began, after the setups it waited for.
    pub started: Duration,
    /// When it finished, well or not.
    pub ready: Duration,
}

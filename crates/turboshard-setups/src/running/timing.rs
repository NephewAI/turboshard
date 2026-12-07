//! This module holds when a setup ran, measured from the start of the shard.

use std::time::Duration;

use turboshard_plan::CapName;

/// # Setup Timing
///
/// When a setup started running and when it was ready, measured from the start
/// of the shard.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SetupTiming {
    /// The capability that the setup provides.
    pub capability: CapName,
    /// When the steps began, after the setups that it waited for.
    pub started: Duration,
    /// When the setup finished, whether it succeeded or failed.
    pub ready: Duration,
}

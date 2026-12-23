//! This module holds when a setup ran, measured from the start of the shard.

use std::time::Duration;

use turboshard_plan::CapName;

/// # Setup Verdict
///
/// Whether the steps of a setup that ran all passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SetupVerdict {
    /// Every step passed, so the tasks that need the setup can start.
    Ready,
    /// A step failed, so the tasks that need the setup fail too.
    Failed,
}

/// # Setup Timing
///
/// When a setup started and ended, measured from the start of the shard, and
/// how it ended.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SetupTiming {
    /// The capability that the setup provides.
    pub capability: CapName,
    /// When the steps began, after the setups that it waited for.
    pub started: Duration,
    /// When the setup finished, whether it succeeded or failed.
    pub ended: Duration,
    /// Whether the setup succeeded.
    pub verdict: SetupVerdict,
}

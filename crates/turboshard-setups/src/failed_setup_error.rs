//! A setup that failed, which fails the tasks that need it.

use turboshard_plan::CapName;

/// A setup that failed, so the tasks that need it fail without starting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct FailedSetupError {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// What went wrong.
    pub reason: String,
}

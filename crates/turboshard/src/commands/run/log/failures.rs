//! How many tasks and setups failed.

use crate::readiness::SetupFailed;
use crate::turbo::shard::ShardOutcome;

/// How many tasks and setups failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failures(pub usize);

impl Failures {
    /// The failed tasks, and the setup when one failed.
    #[must_use]
    pub fn of(outcome: &ShardOutcome, setup: Option<&SetupFailed>) -> Self {
        let tasks = outcome.failed.len();
        Self(tasks.saturating_add(usize::from(setup.is_some())))
    }
}

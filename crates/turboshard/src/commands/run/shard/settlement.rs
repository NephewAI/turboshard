//! The final status of a shard and its setups.

use std::collections::BTreeSet;
use turboshard_turbo::TurboError;

use turboshard_plan::CapName;

use turboshard_setups::FailedSetupError;
use turboshard_setups::{ConditionStatus, RunningSetups};
use turboshard_turbo::{ShardExit, ShardOutcome};

/// How the shard and its setups ended, together with the failed setup if any.
pub(super) struct ShardSettlement {
    /// The status that the post steps use to decide whether they run.
    pub(super) status: ConditionStatus,
    /// The setup that failed, or `None` when none did.
    pub(super) setup: Option<FailedSetupError>,
}

impl ShardSettlement {
    /// Waits for every setup unless the shard was interrupted, then picks the
    /// status.
    pub(super) async fn settle_shard(
        ran: &Result<ShardOutcome, TurboError>,
        setups: &RunningSetups,
        on: &BTreeSet<CapName>,
    ) -> Self {
        let exit = ran.as_ref().ok().map(|outcome| outcome.exit);
        let setup = match exit {
            Some(ShardExit::Interrupted) | None => None,
            Some(_) => setups.wait_for(on).await.err(),
        };
        Self::new(exit, setup)
    }

    /// Picks the status from the shard's exit and the failed setup: cancelled,
    /// success or failure.
    fn new(exit: Option<ShardExit>, setup: Option<FailedSetupError>) -> Self {
        let status = match (exit, &setup) {
            (Some(ShardExit::Interrupted), _) => ConditionStatus::Cancelled,
            (Some(ShardExit::Passed), None) => ConditionStatus::Success,
            _ => ConditionStatus::Failure,
        };
        Self { status, setup }
    }
}

#[cfg(test)]
mod settlement_tests;

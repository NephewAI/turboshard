//! How the shard and its setups ended.

use turboshard_turbo::TurboError;
use std::collections::BTreeSet;

use turboshard_plan::CapName;

use turboshard_setups::FailedSetupError;
use turboshard_setups::{ConditionStatus, RunningSetups};
use turboshard_turbo::shard::{ShardExit, ShardOutcome};

/// How the shard and its setups ended.
pub(super) struct ShardSettlement {
    /// The status the post steps judge themselves by.
    pub(super) status: ConditionStatus,
    /// A setup that failed, if one did.
    pub(super) setup: Option<FailedSetupError>,
}

impl ShardSettlement {
    /// Waits for every setup unless interrupted, and picks the status.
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

    /// The status of a shard that exited so, with its setups' failure.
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
mod tests;

//! Properties of how the end of a shard becomes a status.

use bolero::check;
use bolero_generator::produce;
use turboshard_plan::CapName;

use super::*;

/// How a shard may have ended: with no outcome at all, or with one of its four
/// exits.
const EXITS: [Option<ShardExit>; 5] = [
    None,
    Some(ShardExit::Passed),
    Some(ShardExit::TaskFailed),
    Some(ShardExit::Interrupted),
    Some(ShardExit::HashMismatch),
];

#[test]
fn only_a_passed_shard_with_ready_setups_succeeds_and_an_interrupt_cancels() {
    let failed = produce::<Option<(CapName, String)>>();
    check!().with_generator((0..EXITS.len(), failed)).for_each(
        |(at, failed)| {
            let exit = EXITS.get(*at).copied().flatten();
            let setup = failed.clone().map(|(capability, reason)| {
                FailedSetupError { capability, reason }
            });
            let settled = ShardSettlement::new(exit, setup);
            let wanted = if exit == Some(ShardExit::Interrupted) {
                ConditionStatus::Cancelled
            } else if exit == Some(ShardExit::Passed) && failed.is_none() {
                ConditionStatus::Success
            } else {
                ConditionStatus::Failure
            };
            assert_eq!(settled.status, wanted);
        },
    );
}

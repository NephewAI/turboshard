//! How the end of a shard becomes a status.

use rstest::rstest;
use turboshard_plan::CapName;

use super::*;

#[rstest]
#[case::no_outcome(None, false, ConditionStatus::Failure)]
#[case::no_outcome_and_a_failed_setup(None, true, ConditionStatus::Failure)]
#[case::passed(Some(ShardExit::Passed), false, ConditionStatus::Success)]
#[case::passed_with_a_failed_setup(
    Some(ShardExit::Passed),
    true,
    ConditionStatus::Failure
)]
#[case::task_failed(
    Some(ShardExit::TaskFailed),
    false,
    ConditionStatus::Failure
)]
#[case::hash_mismatch(
    Some(ShardExit::HashMismatch),
    false,
    ConditionStatus::Failure
)]
#[case::interrupted(
    Some(ShardExit::Interrupted),
    false,
    ConditionStatus::Cancelled
)]
#[case::interrupted_with_a_failed_setup(
    Some(ShardExit::Interrupted),
    true,
    ConditionStatus::Cancelled
)]
fn only_a_passed_shard_with_ready_setups_succeeds_and_an_interrupt_cancels(
    #[case] exit: Option<ShardExit>,
    #[case] setup_failed: bool,
    #[case] wanted: ConditionStatus,
) {
    let setup = setup_failed.then(|| FailedSetupError {
        capability: CapName::from("boom"),
        reason: String::from("exit 1"),
    });
    assert_eq!(ShardSettlement::new(exit, setup).status, wanted);
}

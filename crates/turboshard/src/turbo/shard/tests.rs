//! Properties of running a shard: needs, errors and options.

mod faults;
mod needing;

use crate::tests::support::Cases;
use bolero::check;
use turboshard_plan::CacheForce;

use self::faults::Faults;
use self::needing::Asked;
use super::ForceMode;
use crate::turbo::tests::support::{Block, Budget, FixtureWorkspace};

/// Runs of the needs property.
static NEEDS: Budget = Budget::of(Cases::MANY);

#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if NEEDS.spend() {
                let outcome = Block::on(Asked::check(fixture));
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shard_that_cannot_run_fails_as_turbo_or_other() {
    check!().with_type::<Faults>().for_each(|faults| {
        let outcome = Block::on(faults.check());
        assert!(outcome.is_ok(), "{outcome:?}");
    });
}

#[test]
fn a_forced_plan_forces_the_run() {
    check!()
        .exhaustive()
        .with_type::<CacheForce>()
        .for_each(|force| {
            assert_eq!(
                ForceMode::from(*force) == ForceMode::On,
                *force == CacheForce::On
            );
        });
}

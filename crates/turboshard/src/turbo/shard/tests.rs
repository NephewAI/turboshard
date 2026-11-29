//! Properties of running a shard: needs, errors and options.

mod needing;

use crate::tests::support::Cases;
use bolero::check;

use self::needing::Asked;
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

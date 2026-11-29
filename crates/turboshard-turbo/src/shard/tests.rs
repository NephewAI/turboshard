//! Properties of running a shard: needs, errors and options.

mod needing;

use crate::tests::support::CaseCount;
use bolero::check;

use self::needing::NeedAssertions;
use crate::shard::ShardSignals;
use crate::tests::support::{BlockOn, CaseBudget, FixtureWorkspace};

/// Runs of the needs property.
static NEEDS: CaseBudget = CaseBudget::with_cases(CaseCount::MANY);

#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if NEEDS.spend_case() {
                let outcome = BlockOn::run_case(
                    NeedAssertions::check_task_needs(fixture),
                );
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

/// Runs of the listen property.
static LISTENS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn the_process_signals_can_be_listened_for() {
    check!().with_type::<u8>().for_each(|_| {
        if LISTENS.spend_case() {
            assert!(ShardSignals::listen_for_signals().is_ok());
        }
    });
}

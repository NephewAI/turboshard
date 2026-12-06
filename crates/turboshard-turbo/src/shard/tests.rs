//! Properties of running a shard: needs, errors and options.

mod needing;

use bolero::check;

use crate::shard::ShardSignals;
use crate::tests::support::{FixtureWorkspace, block_on_case};

#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(24)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.check_task_needs());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn the_process_signals_can_be_listened_for() {
    check!()
        .with_type::<u8>()
        .with_iterations(12)
        .for_each(|_| {
            assert!(ShardSignals::listen_for_signals().is_ok());
        });
}

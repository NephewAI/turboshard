//! A cancelled shard stops its setups, and what waits on them says so.

use bolero::check;

use super::support::{BlockingRuntime, CancelledCase};

#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_shard_leaves_the_setups_waited_for_unfinished() {
    check!()
        .with_generator(0_usize..3)
        .exhaustive()
        .for_each(|pick| {
            BlockingRuntime::block_on_future(
                CancelledCase::new(*pick).run_case(),
            )
        });
}

//! This module checks that a cancelled shard stops its setups and that whatever
//! waits on them says so.

use bolero::check;

use super::helpers::scratch_repository::{CancelledCase, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_shard_leaves_the_setups_waited_for_unfinished() {
    check!()
        .with_generator(0_usize..3)
        .exhaustive()
        .for_each(|pick| block_on_future(CancelledCase::new(*pick).run_case()));
}

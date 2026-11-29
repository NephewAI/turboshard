//! Remote actions: fetched once from the mock server, then reused.

use bolero::check;

use super::support::{Block, Fetched};

#[tokio::test(flavor = "multi_thread")]
async fn a_remote_action_is_fetched_once_and_one_that_cannot_be_had_says_why() {
    check!()
        .with_generator(0_usize..10)
        .exhaustive()
        .for_each(|n| Block::on(Fetched::new(*n).run()));
}

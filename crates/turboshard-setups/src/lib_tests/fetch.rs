//! This module checks that remote actions are fetched once from the mock server
//! and then reused.

use bolero::check;

use super::helpers::scratch_repository::{FetchedCase, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn a_remote_action_is_fetched_once_and_one_that_cannot_be_had_says_why() {
    check!()
        .with_generator(0_usize..10)
        .exhaustive()
        .for_each(|n| block_on_future(FetchedCase::new(*n).run_case()));
}

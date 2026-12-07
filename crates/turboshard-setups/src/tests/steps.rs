//! This module checks steps that are skipped, that fail or that are let
//! through.

use bolero::check;

use super::support::{TolerantSetup, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn a_step_is_skipped_by_its_if_and_its_failure_counts_unless_tolerated() {
    check!()
        .with_generator((0_usize..4, 0_usize..4))
        .exhaustive()
        .for_each(|(when, tolerate)| {
            block_on_future(TolerantSetup::new(*when, *tolerate).run_case())
        });
}

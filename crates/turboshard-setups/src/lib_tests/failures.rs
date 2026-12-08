//! This module checks that a failed setup fails only the readiness that
//! includes it.

use bolero::check;

use super::helpers::scratch_repository::{FailingSetups, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_setup_fails_only_the_readiness_that_includes_it() {
    check!()
        .with_generator(0_u8..8)
        .exhaustive()
        .for_each(|failing| {
            block_on_future(FailingSetups::new(*failing).run_case())
        });
}

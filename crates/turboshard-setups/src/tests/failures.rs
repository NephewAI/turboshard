//! A failed setup fails only the readiness that includes it.

use bolero::check;

use super::support::{BlockingRuntime, FailingSetups};

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_setup_fails_only_the_readiness_that_includes_it() {
    check!()
        .with_generator((0_u8..8, 1_u8..16))
        .exhaustive()
        .for_each(|(failing, needed)| {
            BlockingRuntime::block_on_future(
                FailingSetups::new(*failing, *needed).run_case(),
            )
        });
}

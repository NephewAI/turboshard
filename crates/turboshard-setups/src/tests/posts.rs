//! Post steps: last registered first, each by its post-if.

use bolero::check;

use super::support::{BlockingRuntime, PostChainCase};

#[tokio::test(flavor = "multi_thread")]
async fn posts_run_last_registered_first_each_by_its_post_if() {
    check!()
        .with_generator(0_u8..3)
        .exhaustive()
        .for_each(|pick| {
            BlockingRuntime::block_on_future(
                PostChainCase::new(*pick).run_case(),
            )
        });
}

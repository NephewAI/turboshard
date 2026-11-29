//! Post steps: last registered first, each by its post-if.

use bolero::check;

use super::support::{Block, PostChain};

#[tokio::test(flavor = "multi_thread")]
async fn posts_run_last_registered_first_each_by_its_post_if() {
    check!()
        .with_generator(0_u8..3)
        .exhaustive()
        .for_each(|pick| Block::on(PostChain::new(*pick).run()));
}

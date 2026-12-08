//! This module checks that post steps run with the last registered first, each
//! judged by its `post-if`.

use bolero::check;

use super::helpers::scratch_repository::{
    InlinePostCase, PostChainCase, PostOrderCase, block_on_future,
};

#[tokio::test(flavor = "multi_thread")]
async fn posts_run_last_registered_first_each_by_its_post_if() {
    check!()
        .with_generator(0_u8..3)
        .exhaustive()
        .for_each(|pick| block_on_future(PostChainCase::new(*pick).run_case()));
}

#[tokio::test(flavor = "multi_thread")]
async fn inline_post_steps_run_by_the_shard_status_and_their_if() {
    check!()
        .with_generator((0_usize..3, 0_usize..5))
        .exhaustive()
        .for_each(|(status, kind)| {
            block_on_future(InlinePostCase::new(*status, *kind).run_case())
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn inline_post_steps_run_last_setup_first_and_read_outputs_and_env() {
    check!()
        .with_generator(0_u8..3)
        .exhaustive()
        .for_each(|value| {
            block_on_future(PostOrderCase::new(*value).run_case())
        });
}

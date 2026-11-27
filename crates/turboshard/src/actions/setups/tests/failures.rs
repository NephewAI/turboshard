//! A failed setup fails only the readiness that includes it.

use bolero::check;

use super::support::{Block, Failures};

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_setup_fails_only_the_readiness_that_includes_it() {
    check!()
        .with_generator((0_u8..8, 1_u8..16))
        .exhaustive()
        .for_each(|(failing, needed)| {
            Block::on(Failures::new(*failing, *needed).run())
        });
}

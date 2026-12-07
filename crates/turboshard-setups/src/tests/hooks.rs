//! This module checks the `pre` and `post` steps of a node action, by their
//! conditions and failures.

use bolero::check;

use super::support::{HookCase, block_on_future};

#[tokio::test(flavor = "multi_thread")]
async fn hooks_run_by_their_conditions_and_a_failed_pre_stops_the_action() {
    check!()
        .with_generator((0_usize..4, 0_usize..4, 0_usize..3))
        .exhaustive()
        .for_each(|(pre, post, fail)| {
            block_on_future(HookCase::new(*pre, *post, *fail).run_case())
        });
}

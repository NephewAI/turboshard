//! A node action's `pre` and `post` steps, by their conditions and failures.

use crate::tests::support::{Budget, Cases};
use bolero::check;

use super::support::{Block, Hooks};

/// How many cases the property below runs.
static HOOKS: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn hooks_run_by_their_conditions_and_a_failed_pre_stops_the_action() {
    check!()
        .with_generator((0_usize..4, 0_usize..4, 0_usize..3))
        .exhaustive()
        .for_each(|(pre, post, fail)| {
            if !HOOKS.spend() {
                return Ok(());
            }
            Block::on(Hooks::new(*pre, *post, *fail).run())
        });
}

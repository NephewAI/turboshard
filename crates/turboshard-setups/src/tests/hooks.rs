//! A node action's `pre` and `post` steps, by their conditions and failures.

use crate::tests::support::{CaseBudget, CaseCount};
use bolero::check;

use super::support::{BlockingRuntime, HookCase};

/// How many cases the property below runs.
static HOOKS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn hooks_run_by_their_conditions_and_a_failed_pre_stops_the_action() {
    check!()
        .with_generator((0_usize..4, 0_usize..4, 0_usize..3))
        .exhaustive()
        .for_each(|(pre, post, fail)| {
            if !HOOKS.try_spend_case() {
                return Ok(());
            }
            BlockingRuntime::block_on_future(
                HookCase::new(*pre, *post, *fail).run_case(),
            )
        });
}

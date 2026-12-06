//! Properties of running a shard: needs, errors and options.

mod needing;

use bolero::check;

use crate::tests::support::{
    CaseBudget, CaseCount, FixtureWorkspace, block_on_case,
};

/// Cases the property runs.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::MANY);

#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES.spend_case() {
                let outcome = block_on_case(fixture.check_task_needs());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

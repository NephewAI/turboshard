//! Properties of running a shard: the capabilities its gates ask for.

mod helpers;

use bolero::check;

use crate::lib_tests::helpers::workspace_runs::{
    FixtureWorkspace, block_on_case,
};

#[tokio::test(flavor = "multi_thread")]
async fn each_task_waits_for_its_own_and_its_prerequisites_needs() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(24)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.check_task_needs());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

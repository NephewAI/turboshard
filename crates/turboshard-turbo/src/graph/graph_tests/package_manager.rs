//! The package manager check against a workspace that has no package manager.

use bolero::check;

use crate::lib_tests::helpers::workspace_runs::{
    FixtureWorkspace, block_on_case,
};

#[tokio::test(flavor = "multi_thread")]
async fn only_a_skipped_check_loads_a_workspace_without_a_package_manager() {
    check!()
        .with_type::<FixtureWorkspace>()
        .with_iterations(12)
        .for_each(|fixture| {
            let outcome = block_on_case(fixture.skips_manager_check());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}

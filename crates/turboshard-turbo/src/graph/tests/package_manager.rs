//! The package manager check against a workspace with none.

use bolero::check;

use crate::tests::support::{
    CaseBudget, CaseCount, FixtureWorkspace, block_on_case,
};

/// How many workspaces the property writes.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[tokio::test(flavor = "multi_thread")]
async fn only_a_skipped_check_loads_a_workspace_without_a_package_manager() {
    check!()
        .with_type::<FixtureWorkspace>()
        .for_each(|fixture| {
            if CASES.spend_case() {
                let outcome = block_on_case(fixture.skips_manager_check());
                assert!(outcome.is_ok(), "{outcome:?}");
            }
        });
}

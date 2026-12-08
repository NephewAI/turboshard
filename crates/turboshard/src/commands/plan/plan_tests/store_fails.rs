//! A plan whose cache cannot store it still succeeds, with a warning.

use rstest::rstest;

use super::helpers::plan_workspaces::{PlanCase, SINGLE};

#[rstest]
#[case::live_cache(false, "")]
#[case::closed_cache(true, "::warning::couldn't finish")]
fn a_failed_store_warns_and_the_plan_still_succeeds(
    #[case] closed: bool,
    #[case] warning: &str,
) {
    let warnings = PlanCase::open(&SINGLE).store_plan_warnings(closed);
    assert!(warnings.contains(warning), "{warnings}");
    assert_eq!(warnings.is_empty(), warning.is_empty());
}

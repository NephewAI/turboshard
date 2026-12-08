//! Properties of a plan whose cache cannot store it, which still succeeds with
//! a warning.

use bolero::check;

use super::helpers::plan_workspaces::{
    Failure, PlanCase, PlanWorkspace, StoreCacheState,
};

#[test]
fn a_failed_store_warns_and_the_plan_still_succeeds() {
    check!()
        .exhaustive()
        .with_type::<StoreCacheState>()
        .for_each(|state| {
            let case = PlanCase::open_case(&PlanWorkspace::single_package())?;
            let annotations = case.store_plan_annotations(*state, &"plan")?;
            let warned = annotations.contains("::warning::couldn't finish");
            assert_eq!(warned, matches!(state, StoreCacheState::Closed));
            Ok::<(), Failure>(())
        });
}

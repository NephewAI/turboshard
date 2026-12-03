//! A plan whose cache can't store it still succeeds, with a warning.

use bolero::check;

use super::support::{Cache, Case, Failure, Workspace};

#[test]
fn a_failed_store_warns_and_the_plan_still_succeeds() {
    check!()
        .exhaustive()
        .with_type::<Cache>()
        .for_each(|state| {
            let case = Case::open(&Workspace::single())?;
            let annotations = case.store_plan_annotations(*state, &"plan")?;
            let warned = annotations.contains("::warning::couldn't finish");
            assert_eq!(warned, matches!(state, Cache::Closed));
            Ok::<(), Failure>(())
        });
}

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
            let stored = case.archive_plan(*state, &"plan")?;
            assert!(stored.ok);
            assert_eq!(stored.local.as_deref(), Some("\"plan\""));
            let warned =
                stored.annotations.contains("::warning::couldn't finish");
            assert_eq!(warned, matches!(state, Cache::Closed));
            Ok::<(), Failure>(())
        });
}

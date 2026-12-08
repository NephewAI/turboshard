//! Properties of the run command on GitHub, which cancels the run and stores
//! the failed list.

use bolero::check;

use super::helpers::run_workspaces::{
    CancelAnswer, CaseError, CheckOutcome, GeneratedRepo, RunEvent,
    RunScenarios,
};

#[test]
fn a_failing_shard_cancels_a_listed_event_and_stores_its_failures() {
    let cases = check!()
        .exhaustive()
        .with_type::<(CheckOutcome, RunEvent, CancelAnswer)>();
    cases.for_each(|(check, event, answer)| {
        let repo = GeneratedRepo::single_package(*check);
        RunScenarios(&repo).run_hosted(*event, *answer)?;
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_failed_list_the_cache_refuses_is_warned_about_and_the_shard_still_fails() {
    check!()
        .exhaustive()
        .with_type::<RunEvent>()
        .for_each(|event| {
            let repo = GeneratedRepo::single_package(CheckOutcome::Fail);
            RunScenarios(&repo).run_hosted_unstorable(*event)?;
            Ok::<(), CaseError>(())
        });
}

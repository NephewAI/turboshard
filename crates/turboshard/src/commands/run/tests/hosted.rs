//! `command: run` on GitHub: it cancels the run and stores the failed list.

use bolero::check;

use super::support::{
    Answer, CaseError, Check, Event, GeneratedRepo, Scenarios,
};

#[test]
fn a_failing_shard_cancels_a_listed_event_and_stores_its_failures() {
    let cases = check!().exhaustive().with_type::<(Check, Event, Answer)>();
    cases.for_each(|(check, event, answer)| {
        let repo = GeneratedRepo::one(*check);
        Scenarios(&repo).hosted_step_variables(*event, *answer)?;
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_failed_list_the_cache_refuses_is_warned_about_and_the_shard_still_fails() {
    check!()
        .exhaustive()
        .with_type::<Event>()
        .for_each(|event| {
            let repo = GeneratedRepo::one(Check::Fail);
            Scenarios(&repo).hosted_unstorable(*event)?;
            Ok::<(), CaseError>(())
        });
}

//! This module holds the properties of the conversion of the run into the one
//! that the planner is given.

use bolero::check;

use super::*;

#[test]
fn the_planned_run_takes_what_the_context_has_and_zeros_the_rest() {
    check!()
        .with_type::<(
            Option<RunId>,
            Option<RunAttempt>,
            Option<String>,
            Option<String>,
        )>()
        .for_each(|(id, attempt, sha, event)| {
            let run = RunContext {
                run_id: *id,
                run_attempt: *attempt,
                sha: sha.clone(),
                event_name: event.clone(),
                ..RunContext::default()
            };
            let planned = turboshard_plan::RunContext::from(&run);
            assert_eq!(planned.run_id, id.unwrap_or(RunId(0)));
            assert_eq!(planned.run_attempt, attempt.unwrap_or(RunAttempt(1)));
            assert_eq!(planned.sha.0, sha.clone().unwrap_or_default());
            assert_eq!(planned.event.0, event.clone().unwrap_or_default());
        });
}

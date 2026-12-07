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
            let fallback = turboshard_plan::RunContext::default();
            assert_eq!(planned.run_id, id.unwrap_or(fallback.run_id));
            assert_eq!(
                planned.run_attempt,
                attempt.unwrap_or(fallback.run_attempt)
            );
            let sha = sha.clone().map_or(fallback.sha, Sha::from);
            assert_eq!(planned.sha, sha);
            let event = event.clone().map_or(fallback.event, Event::from);
            assert_eq!(planned.event, event);
        });
}

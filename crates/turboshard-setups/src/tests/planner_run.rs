//! The planner's run, as the workflow run's variables give it.

use bolero::check;

use crate::RunContext;

/// The run id, attempt, commit and event a workflow run may set.
type RunFacts = (Option<u64>, Option<u32>, Option<String>, Option<String>);

#[test]
fn the_planners_run_takes_what_the_workflow_run_sets_and_defaults_the_rest() {
    check!()
        .with_type::<RunFacts>()
        .for_each(|(id, attempt, sha, event)| {
            let run = RunContext {
                run_id: id.map(turboshard_plan::RunId),
                run_attempt: attempt.map(turboshard_plan::RunAttempt),
                sha: sha.clone(),
                event_name: event.clone(),
                ..RunContext::default()
            };
            let default = turboshard_plan::RunContext::default();
            let wanted = turboshard_plan::RunContext {
                run_id: id.map_or(default.run_id, turboshard_plan::RunId),
                run_attempt: attempt
                    .map_or(default.run_attempt, turboshard_plan::RunAttempt),
                sha: sha
                    .clone()
                    .map_or(default.sha, turboshard_plan::Sha::from),
                event: event
                    .clone()
                    .map_or(default.event, turboshard_plan::Event::from),
            };
            assert_eq!(turboshard_plan::RunContext::from(&run), wanted);
        });
}

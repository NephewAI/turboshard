//! The run's identity in the planner's types.

use turboshard_plan::{Event, RunAttempt, RunContext, RunId, Sha};

use crate::environment::RunContext as Workflow;

impl From<&Workflow> for RunContext {
    /// The run the planner knows; local runs get zeros and empty text.
    fn from(run: &Workflow) -> Self {
        let default = Self::default();
        Self {
            run_id: run.run_id.map_or(default.run_id, |id| RunId(id.0)),
            run_attempt: run
                .run_attempt
                .map_or(default.run_attempt, |attempt| RunAttempt(attempt.0)),
            sha: run
                .sha
                .as_ref()
                .map_or(default.sha, |sha| Sha::from(sha.to_string())),
            event: run
                .event_name
                .as_ref()
                .map_or(default.event, |event| Event::from(event.to_string())),
        }
    }
}

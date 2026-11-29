//! The run's identity in the planner's types.

use turboshard_plan::{Event, RunContext, Sha};
use turboshard_setups::RunContext as Workflow;

/// Reads the planner's view of a run off the workflow's.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RunIdentity;

impl RunIdentity {
    /// The run the planner knows; local runs get zeros and empty text.
    pub(crate) fn from_workflow_run(run: &Workflow) -> RunContext {
        let default = RunContext::default();
        RunContext {
            run_id: run.run_id.unwrap_or(default.run_id),
            run_attempt: run.run_attempt.unwrap_or(default.run_attempt),
            sha: run
                .sha
                .as_ref()
                .map_or(default.sha, |sha| Sha::from(sha.clone())),
            event: run
                .event_name
                .as_ref()
                .map_or(default.event, |event| Event::from(event.clone())),
        }
    }
}

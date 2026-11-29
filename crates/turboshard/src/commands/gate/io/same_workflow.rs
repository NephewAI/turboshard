//! This run, and the query for the runs of its workflow, event and branch.

use super::RunError;
use crate::actions::api::{
    Branch, EventName, NewestRuns, RunQuery, WorkflowPath,
};
use crate::actions::protocol::Message;
use crate::environment::{RunContext, RunId};

/// How many of the newest runs the newer-run lookup reads.
const NEWEST: NewestRuns = NewestRuns(10);

/// This run, and the query for the runs of its workflow, event and branch.
pub(super) struct SameWorkflow {
    /// This run.
    pub(super) this: RunId,
    /// Every run of the same workflow, event and branch.
    pub(super) query: RunQuery,
}

/// What the runner set, or the error naming what it didn't.
fn needed<T: Clone>(value: Option<&T>, name: &str) -> Result<T, RunError> {
    value.cloned().ok_or_else(|| RunError::Missing {
        name: Message::from(name),
    })
}

impl SameWorkflow {
    /// The query from the run's own workflow, event and branch.
    pub(super) fn of(run: &RunContext) -> Result<Self, RunError> {
        let this = needed(run.run_id.as_ref(), "GITHUB_RUN_ID")?;
        let workflow =
            needed(run.workflow_ref.as_ref(), "GITHUB_WORKFLOW_REF")?;
        let event = needed(run.event_name.as_ref(), "GITHUB_EVENT_NAME")?;
        let head = run
            .head_ref
            .as_ref()
            .filter(|head| !head.as_ref().is_empty());
        let branch = match head {
            Some(head) => head.to_string(),
            None => {
                needed(run.ref_name.as_ref(), "GITHUB_REF_NAME")?.to_string()
            }
        };
        let file = workflow.as_ref().split('@').next().unwrap_or_default();
        let file = file.rsplit('/').next().unwrap_or_default();
        let query = RunQuery {
            workflow: WorkflowPath(file.to_owned()),
            branch: Some(Branch(branch)),
            event: Some(EventName(event.to_string())),
            newest: Some(NEWEST),
            ..RunQuery::default()
        };
        Ok(Self { this, query })
    }
}

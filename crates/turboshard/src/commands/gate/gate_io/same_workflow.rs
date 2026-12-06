//! This run, and the query for the runs of its workflow, event and branch.

use super::RunError;
use crate::commands::MissingRunVariableError;
use crate::actions::api::{NewestRuns, RunQuery};
use camino::Utf8PathBuf;
use turboshard_plan::RunId;
use turboshard_setups::RunContext;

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
fn require_field<T: Clone>(
    value: Option<&T>,
    name: &'static str,
) -> Result<T, MissingRunVariableError> {
    value.cloned().ok_or(MissingRunVariableError(name))
}

impl TryFrom<&RunContext> for SameWorkflow {
    type Error = RunError;

    /// The query from the run's own workflow, event and branch.
    fn try_from(run: &RunContext) -> Result<Self, RunError> {
        let this = require_field(run.run_id.as_ref(), "GITHUB_RUN_ID")?;
        let workflow =
            require_field(run.workflow_ref.as_ref(), "GITHUB_WORKFLOW_REF")?;
        let event =
            require_field(run.event_name.as_ref(), "GITHUB_EVENT_NAME")?;
        let head = run
            .head_ref
            .as_ref()
            .filter(|head| !head.as_str().is_empty());
        let branch = match head {
            Some(head) => head.clone(),
            None => {
                require_field(run.ref_name.as_ref(), "GITHUB_REF_NAME")?.clone()
            }
        };
        let file = workflow.as_str().split('@').next().unwrap_or_default();
        let file = file.rsplit('/').next().unwrap_or_default();
        let query = RunQuery {
            workflow: Utf8PathBuf::from(file),
            branch: Some(branch),
            event: Some(event.clone()),
            newest: Some(NEWEST),
            ..RunQuery::default()
        };
        Ok(Self { this, query })
    }
}

//! The identity of this run and the GitHub query that lists the runs of its
//! workflow, event and branch.

use crate::commands::MissingRunVariableError;
use crate::github::{NewestRuns, RunQuery};
use camino::Utf8PathBuf;
use turboshard_plan::RunId;
use turboshard_setups::RunContext;

/// The number of newest runs the newer-run lookup reads.
const NEWEST: NewestRuns = NewestRuns(10);

/// # Same-Workflow Run Query
///
/// This run's id with the query that lists the runs of its workflow, event and
/// branch.
pub(super) struct SameWorkflow {
    /// The id of this run, from `GITHUB_RUN_ID`.
    pub(super) this: RunId,
    /// The query for every run of the same workflow file, event and branch.
    pub(super) query: RunQuery,
}

/// Returns the value the runner set, or an error naming the run variable that
/// is missing.
fn require_field<T: Clone>(
    value: Option<&T>,
    name: &'static str,
) -> Result<T, MissingRunVariableError> {
    value.cloned().ok_or(MissingRunVariableError(name))
}

impl TryFrom<&RunContext> for SameWorkflow {
    type Error = eyre::Report;

    /// Builds the query from `GITHUB_WORKFLOW_REF`, `GITHUB_EVENT_NAME` and the
    /// pull request head or ref name.
    fn try_from(run: &RunContext) -> eyre::Result<Self> {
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

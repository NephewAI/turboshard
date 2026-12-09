//! The identity of this run and the GitHub query that lists the runs of its
//! workflow, event and branch.

use crate::environment::ProcessEnvironment;
use crate::github::{NewestRuns, RunQuery};
use camino::Utf8PathBuf;
use turboshard_plan::RunId;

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

impl From<&ProcessEnvironment> for SameWorkflow {
    /// Builds the query from `GITHUB_WORKFLOW_REF`, `GITHUB_EVENT_NAME` and the
    /// pull request head or ref name.
    fn from(environment: &ProcessEnvironment) -> Self {
        let run = &environment.guaranteed;
        let head = environment
            .run
            .head_ref
            .as_ref()
            .filter(|head| !head.is_empty());
        let branch = head.unwrap_or(&run.ref_name).clone();
        let file = run.workflow_ref.split('@').next().unwrap_or_default();
        let file = file.rsplit('/').next().unwrap_or_default();
        Self {
            this: run.run_id,
            query: RunQuery {
                workflow: Utf8PathBuf::from(file),
                branch: Some(branch),
                event: Some(run.event_name.clone()),
                newest: Some(NEWEST),
                ..RunQuery::default()
            },
        }
    }
}

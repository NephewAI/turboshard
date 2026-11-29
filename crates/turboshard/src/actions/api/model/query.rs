//! Which workflow runs to list.

use super::RunStatus;
use crate::actions::api::{Branch, EventName, NewestRuns, WorkflowPath};

/// Which workflow runs to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunQuery {
    /// Only runs of this workflow file.
    pub workflow: WorkflowPath,
    /// Only runs on this branch.
    pub branch: Option<Branch>,
    /// Only runs an event started.
    pub event: Option<EventName>,
    /// Only runs in this status.
    pub status: Option<RunStatus>,
    /// Stop paging once this many runs of the workflow are in hand.
    pub newest: Option<NewestRuns>,
}

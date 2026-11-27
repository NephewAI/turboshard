//! Which workflow runs to list.

use super::RunStatus;
use crate::actions::api::{Branch, EventName, NewestRuns, WorkflowPath};

/// Which workflow runs to list, narrowed one filter at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl RunQuery {
    /// Every run of a workflow file.
    #[must_use]
    pub fn new(workflow: WorkflowPath) -> Self {
        Self {
            workflow,
            branch: None,
            event: None,
            status: None,
            newest: None,
        }
    }

    /// Narrows to a branch.
    #[must_use]
    pub fn on_branch(self, branch: Branch) -> Self {
        Self {
            branch: Some(branch),
            ..self
        }
    }

    /// Narrows to an event.
    #[must_use]
    pub fn from_event(self, event: EventName) -> Self {
        Self {
            event: Some(event),
            ..self
        }
    }

    /// Narrows to a status.
    #[must_use]
    pub fn in_status(self, status: RunStatus) -> Self {
        Self {
            status: Some(status),
            ..self
        }
    }

    /// Stops paging once enough runs are in hand.
    #[must_use]
    pub fn at_least(self, newest: NewestRuns) -> Self {
        Self {
            newest: Some(newest),
            ..self
        }
    }
}

//! The model of one workflow run as GitHub lists it.

use jiff::Timestamp;
use turboshard_plan::{RunAttempt, RunId};

use crate::github::wire;

/// # Workflow Run Attempt
///
/// One attempt of a workflow run, as GitHub lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowRun {
    /// The run's id.
    pub id: RunId,
    /// Which attempt this is, counted from 1.
    pub attempt: RunAttempt,
    /// When the run last changed.
    pub updated_at: Timestamp,
}

impl From<wire::WireListing> for WorkflowRun {
    fn from(run: wire::WireListing) -> Self {
        Self {
            id: RunId(run.id.into_inner()),
            attempt: RunAttempt(run.run_attempt.unwrap_or(1)),
            updated_at: run.updated_at,
        }
    }
}

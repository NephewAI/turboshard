//! Which workflow runs to list.

use super::RunStatus;
use camino::Utf8PathBuf;
use crate::actions::api::{NewestRuns};

/// Which workflow runs to list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunQuery {
    /// Only runs of this workflow file.
    pub workflow: Utf8PathBuf,
    /// Only runs on this branch.
    pub branch: Option<String>,
    /// Only runs an event started.
    pub event: Option<String>,
    /// Only runs in this status.
    pub status: Option<RunStatus>,
    /// Stop paging once this many runs of the workflow are in hand.
    pub newest: Option<NewestRuns>,
}

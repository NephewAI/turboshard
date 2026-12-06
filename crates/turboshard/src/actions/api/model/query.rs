//! Which workflow runs to list.

use camino::Utf8PathBuf;

/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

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
    pub status: Option<String>,
    /// Stop paging once this many runs of the workflow are in hand.
    pub newest: Option<NewestRuns>,
}

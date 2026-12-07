//! The query that selects which workflow runs to list.

use camino::Utf8PathBuf;

/// # Newest Runs Count
///
/// How many of the newest matching runs a listing needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewestRuns(pub u8);

/// # Workflow Run Query
///
/// The filters that select which runs of a workflow to list. A filter that is
/// `None` matches every run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunQuery {
    /// Only runs of this workflow file, as a path such as
    /// `.github/workflows/build.yml`.
    pub workflow: Utf8PathBuf,
    /// Only runs on this branch.
    pub branch: Option<String>,
    /// Only runs that this event started, such as `push`.
    pub event: Option<String>,
    /// Only runs in this status, such as `completed`.
    pub status: Option<String>,
    /// Stops paging once this many runs of the workflow are in hand.
    pub newest: Option<NewestRuns>,
}

//! The result of loading a graph: the task graph, its remote cache and the
//! workspace layout.

use turboshard_plan::WorkspaceLayout;

use super::TaskGraph;
use crate::cache::RemoteCache;

/// # Loaded Turbo Graph
///
/// A task graph together with the remote cache that turbo's run builder created
/// for it.
#[derive(Debug)]
pub struct LoadedGraph {
    /// The tasks of turbo's run, ordered by id.
    pub graph: TaskGraph,
    /// The remote cache configured from `TURBO_TOKEN`, `TURBO_TEAMID` and
    /// `TURBO_API`.
    pub cache: RemoteCache,
    /// Where the packages are, what they depend on, and the files each task
    /// reads outside its package.
    pub packages: WorkspaceLayout,
}

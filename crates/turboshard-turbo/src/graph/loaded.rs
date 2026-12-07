//! The result of loading a graph: the task graph, its remote cache and the
//! package directories.

use std::collections::BTreeMap;

use turboshard_plan::PackageName;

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
    /// The directory of each package that has tasks, relative to the repository
    /// root; the root package maps to an empty string.
    pub packages: BTreeMap<PackageName, String>,
}

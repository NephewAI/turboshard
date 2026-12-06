//! A loaded graph with its cache.

use std::collections::BTreeMap;

use turboshard_plan::PackageName;

use super::TaskGraph;
use crate::cache::RemoteCache;

/// A loaded graph, and the remote cache turbo's run builder made for it.
#[derive(Debug)]
pub struct LoadedGraph {
    /// The tasks.
    pub graph: TaskGraph,
    /// The cache from `TURBO_TOKEN`, `TURBO_TEAMID` and `TURBO_API`.
    pub cache: RemoteCache,
    /// Where the packages with tasks live, `""` for the root.
    pub packages: BTreeMap<PackageName, String>,
}

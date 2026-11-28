//! A loaded graph with its cache.

use super::{Graph, PackageDirs};
use crate::turbo::cache::RemoteCache;

/// A loaded graph, and the remote cache turbo's run builder made for it.
#[derive(Debug)]
pub struct Loaded {
    /// The tasks.
    pub graph: Graph,
    /// The cache from `TURBO_TOKEN`, `TURBO_TEAMID` and `TURBO_API`.
    pub cache: RemoteCache,
    /// Where the packages live.
    pub packages: PackageDirs,
}

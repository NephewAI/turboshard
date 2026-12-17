//! The counted state of the fixed fleets: free runners and offline fleets.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{FreeFleet, FreeRunners, PoolName};

/// The free runners of each fixed fleet and the fleets with no runner online.
#[derive(Debug, Default)]
pub(in crate::commands::plan) struct FleetCounts {
    /// The number of free runners of each fixed fleet, by pool name.
    pub(in crate::commands::plan) free: BTreeMap<PoolName, FreeRunners>,
    /// The fleets whose probe listed runners but none online.
    pub(in crate::commands::plan) offline: BTreeSet<PoolName>,
}

impl FromIterator<FreeFleet> for FleetCounts {
    fn from_iter<T: IntoIterator<Item = FreeFleet>>(fleets: T) -> Self {
        fleets
            .into_iter()
            .fold(Self::default(), |mut counts, fleet| {
                if fleet.is_offline() {
                    counts.offline.insert(fleet.pool.clone());
                }
                counts.free.insert(fleet.pool, fleet.runners);
                counts
            })
    }
}

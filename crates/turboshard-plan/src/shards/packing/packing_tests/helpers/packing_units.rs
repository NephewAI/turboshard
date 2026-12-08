//! Helpers for the packing tests: plain runners, units that ask for time, and a
//! fill.

use std::time::Duration;

use crate::names::{CapName, JobGroup};
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::runners::pool::RunnerPool;
use crate::runners::profile::{RunnerSpeed, ShardProfile, TaskConcurrency};
use crate::runners::routing::RoutingClass;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

/// A runner's speed and the number of tasks that it runs at once.
pub(crate) type RunnerLane = (RunnerSpeed, TaskConcurrency);

/// One task at a time, at normal speed.
pub(crate) const PLAIN: RunnerLane = (RunnerSpeed::ONE, TaskConcurrency::ONE);

impl ShardUnit {
    /// Builds a unit that takes this long and needs these setups.
    pub(crate) fn from_duration_and_setups(
        duration: Duration,
        setup: &[CapName],
    ) -> Self {
        let setup = setup.iter().cloned().collect();
        Self {
            duration,
            setup,
            ..Self::default()
        }
    }
}

/// Builds copies of a pool, one per lane, each with that lane's speed.
pub(crate) fn pools_of(
    pool: &RunnerPool,
    lanes: &[RunnerLane],
) -> Vec<RunnerPool> {
    let with = |(speed, concurrency): &RunnerLane| RunnerPool {
        shard: ShardProfile {
            speed: *speed,
            concurrency: *concurrency,
            ..ShardProfile::default()
        },
        ..pool.clone()
    };
    lanes.iter().map(with).collect()
}

/// Builds empty runners on these pools and then deals every unit onto them.
pub(crate) fn fill_plain<'p>(
    units: &[ShardUnit],
    pools: &'p [RunnerPool],
    caps: &CapabilitySet,
) -> Vec<ShardDraft<'p>> {
    let pools = pools.iter().enumerate();
    let mut drafts: Vec<_> =
        pools.map(|(at, p)| ShardDraft::new(at, p)).collect();
    let class = RoutingClass {
        units: (0..units.len()).collect(),
        pools: vec![0],
        duration: Duration::ZERO,
        group: JobGroup::default(),
    };
    class.pack_units(units, &mut drafts, caps);
    drafts
}

/// Builds units that take these times and need nothing set up.
pub(crate) fn timed_units(times: &[u16]) -> Vec<ShardUnit> {
    times
        .iter()
        .map(|time| ShardUnit::from_duration_and_setups(to_millis(*time), &[]))
        .collect()
}

/// Builds a one-setup config and units that take these times, some of which
/// need it.
pub(crate) fn build_demanding_units(
    demands: &[(u16, bool)],
) -> (CapabilitySet, Vec<ShardUnit>) {
    let setup = CapName::from("s");
    let kind = CapabilityKind::Setup(Duration::from_secs(2));
    let caps = CapabilitySet {
        defined: [(setup.clone(), kind)].into(),
    };
    let unit = |(time, needs): &(u16, bool)| {
        ShardUnit::from_duration_and_setups(
            to_millis(*time),
            needs.then(|| setup.clone()).as_slice(),
        )
    };
    (caps, demands.iter().map(unit).collect())
}

/// Builds a time of this many milliseconds.
pub(crate) fn to_millis(millis: u16) -> Duration {
    Duration::from_millis(u64::from(millis))
}

/// Builds a copy of a pool with these capabilities.
pub(crate) fn pool_having(pool: &RunnerPool, has: Vec<CapName>) -> RunnerPool {
    RunnerPool {
        has,
        ..pool.clone()
    }
}

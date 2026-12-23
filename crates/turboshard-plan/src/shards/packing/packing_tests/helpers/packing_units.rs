//! Helpers for the packing tests: plain runners, units that ask for time, and a
//! fill.

use std::time::Duration;

use crate::names::{CapName, JobGroup};
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::runners::pool::{RunnerCost, RunnerPool};
use crate::runners::profile::{ShardProfile, TaskConcurrency, TimeFactor};
use crate::runners::routing::RoutingClass;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

/// One task at a time.
pub(crate) const PLAIN: TaskConcurrency = TaskConcurrency::ONE;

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

/// Builds copies of a pool, one per concurrency.
pub(crate) fn pools_of(
    pool: &RunnerPool,
    lanes: &[TaskConcurrency],
) -> Vec<RunnerPool> {
    let with = |concurrency: &TaskConcurrency| RunnerPool {
        shard: ShardProfile {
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
    fill_capped(units, pools, caps, None)
}

/// Builds a free or paid copy of a pool that runs at this time factor and
/// concurrency.
pub(crate) fn pool_priced(
    pool: &RunnerPool,
    free: bool,
    factor: TimeFactor,
    concurrency: TaskConcurrency,
) -> RunnerPool {
    RunnerPool {
        cost: RunnerCost(if free { 0.0 } else { 1.0 }),
        shard: ShardProfile {
            concurrency,
            time_factor: factor,
            ..ShardProfile::default()
        },
        ..pool.clone()
    }
}

/// Deals every unit onto empty runners on these pools, within the wall target.
pub(crate) fn fill_capped<'p>(
    units: &[ShardUnit],
    pools: &'p [RunnerPool],
    caps: &CapabilitySet,
    wall: Option<Duration>,
) -> Vec<ShardDraft<'p>> {
    let pools = pools.iter().enumerate();
    let mut drafts: Vec<_> =
        pools.map(|(at, p)| ShardDraft::new(at, p)).collect();
    let class = RoutingClass {
        units: (0..units.len()).collect(),
        pools: vec![0],
        duration: Duration::ZERO,
        longest: Duration::ZERO,
        ram_time: Duration::ZERO,
        group: JobGroup::default(),
    };
    class.pack_units(units, &mut drafts, caps, wall);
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
        ..CapabilitySet::default()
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

/// Returns the seconds of work that a full runner of the pool does in one.
pub(crate) fn rate_of(pool: &RunnerPool) -> f64 {
    f64::from(pool.shard.measure_throughput()) / 100.0
}

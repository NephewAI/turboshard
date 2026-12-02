//! Packing helpers: plain runners, units that ask for time, and a fill.

use crate::capability_set::{CapabilityKind, CapabilitySet};
use crate::duration::{DurationMillis, DurationSeconds};
use crate::fill_drafts::fill_drafts;
use crate::names::{CapName, JobGroup};
use crate::routing_class::RoutingClass;
use crate::runner_pool::RunnerPool;
use crate::runner_shard::ShardDraft;
use crate::shard_profile::{RunnerSpeed, ShardProfile, TaskConcurrency};
use crate::shard_unit::ShardUnit;

/// A runner's speed and how many tasks it runs at once.
pub(super) type RunnerLane = (RunnerSpeed, TaskConcurrency);

/// One task at a time, at normal speed.
pub(super) const PLAIN: RunnerLane = (RunnerSpeed::ONE, TaskConcurrency::ONE);

impl ShardUnit {
    /// A unit that takes this long and needs these setups.
    pub(super) fn from_duration_and_setups(
        duration: DurationMillis,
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

/// Copies of a pool, one per lane, each with that lane's speed.
pub(super) fn pools_of(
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

/// Empty runners on these pools, then every unit dealt onto them.
pub(super) fn fill_plain<'p>(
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
        duration: DurationMillis::default(),
        group: JobGroup::default(),
    };
    fill_drafts(&class, units, &mut drafts, caps);
    drafts
}

/// Units that take these times and need nothing set up.
pub(super) fn timed_units(times: &[DurationMillis]) -> Vec<ShardUnit> {
    times
        .iter()
        .map(|time| ShardUnit::from_duration_and_setups(*time, &[]))
        .collect()
}

/// A one-setup config and units that take these times, some needing it.
pub(super) fn build_demanding_units(
    demands: &[(DurationMillis, bool)],
) -> (CapabilitySet, Vec<ShardUnit>) {
    let setup = CapName::from("s");
    let kind = CapabilityKind::Setup(DurationSeconds(2));
    let caps = CapabilitySet {
        defined: [(setup.clone(), kind)].into(),
    };
    let unit = |(time, needs): &(DurationMillis, bool)| {
        ShardUnit::from_duration_and_setups(
            *time,
            needs.then(|| setup.clone()).as_slice(),
        )
    };
    (caps, demands.iter().map(unit).collect())
}

/// A copy of a pool with these capabilities.
pub(super) fn pool_having(pool: &RunnerPool, has: Vec<CapName>) -> RunnerPool {
    RunnerPool {
        has,
        ..pool.clone()
    }
}

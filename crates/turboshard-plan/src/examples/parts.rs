//! The pools and classes the scenarios are built from.

use crate::names::{JobGroup, Label, PoolName};
use crate::pool::{
    FleetKind, OnFull, PoolPriority, RunnerCost, RunnerPool, RunsOn,
};
use crate::profile::ShardProfile;
use crate::routing::{PoolIndex, RoutingClass, UnitIndex};
use crate::time::{DurationMillis, DurationSeconds};

/// Units of a big scenario class, so that units never limit the runners.
pub(super) const UNITS: usize = 400;

/// A pool in group `linux` with the default shard profile.
pub(super) fn build_pool(
    name: &str,
    fleet: FleetKind,
    priority: i32,
    cost: f64,
) -> RunnerPool {
    RunnerPool {
        name: PoolName::from(name),
        group: JobGroup::from("linux"),
        runs_on: RunsOn::Labels(vec![Label::from(name)]),
        has: Vec::new(),
        refuses: Vec::new(),
        fleet,
        on_full: OnFull::Queue,
        priority: PoolPriority(priority),
        cost: RunnerCost(cost),
        shard: ShardProfile::default(),
    }
}

/// A `linux` class of `units` units taking `seconds`, for these pools.
pub(super) fn build_class(
    units: usize,
    seconds: DurationSeconds,
    pools: &[usize],
) -> RoutingClass {
    let mut pools = pools.iter().copied().map(PoolIndex);
    RoutingClass {
        group: JobGroup::from("linux"),
        units: (0..units).map(UnitIndex).collect(),
        duration: DurationMillis::from(seconds),
        first_choice: pools.next().unwrap_or(PoolIndex(0)),
        then: pools.collect(),
    }
}

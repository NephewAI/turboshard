//! The pools and classes the scenarios are built from.

use crate::names::{JobGroup, Label, PoolName};
use crate::pool::{Cost, Fleet, OnFull, Pool, Priority, RunsOn};
use crate::profile::ShardProfile;
use crate::routing::{Class, PoolIndex, UnitIndex};
use crate::time::{Milliseconds, Seconds};

/// Units of a big scenario class, so that units never limit the runners.
pub(super) const UNITS: usize = 400;

/// A pool in group `linux` with the default shard profile.
pub(super) fn pool(name: &str, fleet: Fleet, priority: i32, cost: f64) -> Pool {
    Pool {
        name: PoolName::from(name),
        group: JobGroup::from("linux"),
        runs_on: RunsOn::Labels(vec![Label::from(name)]),
        has: Vec::new(),
        refuses: Vec::new(),
        fleet,
        on_full: OnFull::Queue,
        priority: Priority(priority),
        cost: Cost(cost),
        shard: ShardProfile::default(),
    }
}

/// A `linux` class of `units` units taking `seconds`, for these pools.
pub(super) fn class(units: usize, seconds: Seconds, pools: &[usize]) -> Class {
    let mut pools = pools.iter().copied().map(PoolIndex);
    Class {
        group: JobGroup::from("linux"),
        units: (0..units).map(UnitIndex).collect(),
        duration: Milliseconds::from(seconds),
        first_choice: pools.next().unwrap_or(PoolIndex(0)),
        then: pools.collect(),
    }
}

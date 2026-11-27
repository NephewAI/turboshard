//! Scenarios the doc examples and the properties share.

use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::max::Max;
use crate::names::{JobGroup, Label, PoolName};
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::pool::{Cost, Fleet, OnFull, Pool, Priority, RunsOn};
use crate::profile::ShardProfile;
use crate::routing::{Class, PoolIndex, UnitIndex};
use crate::time::{Milliseconds, Seconds};

/// Units each scenario's classes hold, enough that units never limit the runners.
const UNITS: usize = 400;

/// A pool in group `linux` with the default shard profile.
fn pool(name: &str, fleet: Fleet, priority: i32, cost: f64) -> Pool {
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

/// A class of `units` units in group `linux`, taking `seconds`, eligible for these pools.
fn class(units: usize, seconds: Seconds, pools: &[usize]) -> Class {
    let mut pools = pools.iter().copied().map(PoolIndex);
    Class {
        group: JobGroup::from("linux"),
        units: (0..units).map(UnitIndex).collect(),
        duration: Milliseconds::from(seconds),
        first_choice: pools.next().unwrap_or(PoolIndex(0)),
        then: pools.collect(),
    }
}

/// One pool with no limit, and one class of many units: only the formula decides.
#[derive(Debug, Clone, PartialEq)]
pub struct OverflowOnly {
    /// The scenario as a placement.
    placement: Placement,
}

impl OverflowOnly {
    /// A run of this many planned seconds.
    #[must_use]
    pub fn run(seconds: Seconds) -> Self {
        let slots = vec![Slot {
            pool: pool("ubuntu", Fleet::Unlimited, 0, 1.0),
            free: None,
        }];
        Self {
            placement: Placement {
                slots,
                classes: vec![class(UNITS, seconds, &[0])],
            },
        }
    }

    /// Places the run's runners.
    pub fn place(&self, cap: Option<Max>) -> Result<PlacedRunners, PlanError> {
        self.placement.place(cap)
    }
}

/// nephew's pools: trx, a fixed fleet, then `StarSling`, which has no limit.
#[derive(Debug, Clone, PartialEq)]
pub struct Nephew {
    /// The run's planned seconds.
    seconds: Seconds,
    /// Free trx runners.
    trx_free: FreeRunners,
}

impl Nephew {
    /// A run of this many planned seconds with 14 trx runners free.
    #[must_use]
    pub fn run(seconds: Seconds) -> Self {
        Self {
            seconds,
            trx_free: FreeRunners(14),
        }
    }

    /// The same run with this many trx runners free.
    #[must_use]
    pub fn with_trx_free(self, free: FreeRunners) -> Self {
        Self {
            trx_free: free,
            ..self
        }
    }

    /// The trx pool.
    #[must_use]
    pub fn trx() -> PoolName {
        PoolName::from("trx")
    }

    /// The `StarSling` pool.
    #[must_use]
    pub fn starsling() -> PoolName {
        PoolName::from("starsling")
    }

    /// Places the run's runners.
    pub fn place(&self, cap: Option<Max>) -> Result<PlacedRunners, PlanError> {
        let trx = pool("trx", Fleet::Fixed, 100, 0.0);
        let starsling = pool("starsling", Fleet::Unlimited, 50, 1.0);
        let slots = vec![
            Slot {
                pool: trx,
                free: Some(self.trx_free),
            },
            Slot {
                pool: starsling,
                free: None,
            },
        ];
        let classes = vec![class(UNITS, self.seconds, &[0, 1])];
        Placement { slots, classes }.place(cap)
    }
}

/// A big class that fits only a box with three free runners, and a small one that waits on a full trx.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoClasses {
    /// The scenario as a placement.
    placement: Placement,
}

impl TwoClasses {
    /// 300 units on a box with 3 free; 2 plain units on a full trx.
    #[must_use]
    pub fn big_and_small() -> Self {
        let slots = vec![
            Slot {
                pool: pool("box", Fleet::Fixed, 100, 0.0),
                free: Some(FreeRunners(3)),
            },
            Slot {
                pool: pool("trx", Fleet::Fixed, 90, 0.0),
                free: Some(FreeRunners(0)),
            },
        ];
        let classes =
            vec![class(300, Seconds(420), &[0]), class(2, Seconds(20), &[1])];
        Self {
            placement: Placement { slots, classes },
        }
    }

    /// Places the runners.
    pub fn place(&self, cap: Option<Max>) -> Result<PlacedRunners, PlanError> {
        self.placement.place(cap)
    }
}

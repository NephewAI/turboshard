//! nephew's pools: a fixed fleet and one with no limit.

use super::parts::{UNITS, class, pool};
use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::max::Max;
use crate::names::PoolName;
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::pool::Fleet;
use crate::time::Seconds;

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

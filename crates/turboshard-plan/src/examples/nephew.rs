//! nephew's pools: a fixed fleet and one with no limit.

use super::parts::{UNITS, build_class, build_pool};
use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::max::MaxRunners;
use crate::names::PoolName;
use crate::placement::{PlacedRunners, PoolSlot, RunnerPlacement};
use crate::pool::FleetKind;
use crate::time::DurationSeconds;

/// nephew's pools: trx, a fixed fleet, then `StarSling`, which has no limit.
#[derive(Debug, Clone, PartialEq)]
pub struct NephewRun {
    /// The run's planned seconds.
    seconds: DurationSeconds,
    /// Free trx runners.
    trx_free: FreeRunners,
}

impl NephewRun {
    /// A run of this many planned seconds with 14 trx runners free.
    #[must_use]
    pub fn from_seconds(seconds: DurationSeconds) -> Self {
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
    pub fn trx_pool() -> PoolName {
        PoolName::from("trx")
    }

    /// The `StarSling` pool.
    #[must_use]
    pub fn starsling_pool() -> PoolName {
        PoolName::from("starsling")
    }

    /// Places the run's runners.
    pub fn place_runners(
        &self,
        cap: Option<MaxRunners>,
    ) -> Result<PlacedRunners, PlanError> {
        let trx = build_pool("trx", FleetKind::Fixed, 100, 0.0);
        let starsling = build_pool("starsling", FleetKind::Unlimited, 50, 1.0);
        let slots = vec![
            PoolSlot {
                pool: trx,
                free: Some(self.trx_free),
            },
            PoolSlot {
                pool: starsling,
                free: None,
            },
        ];
        let classes = vec![build_class(UNITS, self.seconds, &[0, 1])];
        RunnerPlacement { slots, classes }.place_runners(cap)
    }
}

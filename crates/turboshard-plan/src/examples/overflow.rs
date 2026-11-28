//! One pool with no limit, and one class of many units.

use super::parts::{UNITS, build_class, build_pool};
use crate::error::PlanError;
use crate::max::MaxRunners;
use crate::placement::{PlacedRunners, PoolSlot, RunnerPlacement};
use crate::pool::FleetKind;
use crate::time::DurationSeconds;

/// One pool with no limit, and one class of many units.
#[derive(Debug, Clone, PartialEq)]
pub struct OverflowOnly {
    /// The scenario as a placement.
    placement: RunnerPlacement,
}

impl OverflowOnly {
    /// A run of this many planned seconds.
    #[must_use]
    pub fn from_seconds(seconds: DurationSeconds) -> Self {
        let slots = vec![PoolSlot {
            pool: build_pool("ubuntu", FleetKind::Unlimited, 0, 1.0),
            free: None,
        }];
        Self {
            placement: RunnerPlacement {
                slots,
                classes: vec![build_class(UNITS, seconds, &[0])],
            },
        }
    }

    /// Places the run's runners.
    pub fn place_runners(
        &self,
        cap: Option<MaxRunners>,
    ) -> Result<PlacedRunners, PlanError> {
        self.placement.place_runners(cap)
    }
}

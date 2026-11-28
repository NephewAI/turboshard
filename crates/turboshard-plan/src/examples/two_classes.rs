//! A big class and a small one that compete for runners.

use super::parts::{build_class, build_pool};
use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::max::MaxRunners;
use crate::placement::{PlacedRunners, PoolSlot, RunnerPlacement};
use crate::pool::FleetKind;
use crate::time::DurationSeconds;

/// A big class that fits only a box with 3 free runners, and a small one.
#[derive(Debug, Clone, PartialEq)]
pub struct TwoClasses {
    /// The scenario as a placement.
    placement: RunnerPlacement,
}

impl TwoClasses {
    /// 300 units on a box with 3 free; 2 plain units on a full trx.
    #[must_use]
    pub fn build_big_and_small() -> Self {
        let slots = vec![
            PoolSlot {
                pool: build_pool("box", FleetKind::Fixed, 100, 0.0),
                free: Some(FreeRunners(3)),
            },
            PoolSlot {
                pool: build_pool("trx", FleetKind::Fixed, 90, 0.0),
                free: Some(FreeRunners(0)),
            },
        ];
        let classes = vec![
            build_class(300, DurationSeconds(420), &[0]),
            build_class(2, DurationSeconds(20), &[1]),
        ];
        Self {
            placement: RunnerPlacement { slots, classes },
        }
    }

    /// Places the runners.
    pub fn place_runners(
        &self,
        cap: Option<MaxRunners>,
    ) -> Result<PlacedRunners, PlanError> {
        self.placement.place_runners(cap)
    }
}

//! A big class and a small one that compete for runners.

use super::parts::{class, pool};
use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::max::Max;
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::pool::Fleet;
use crate::time::Seconds;

/// A big class that fits only a box with 3 free runners, and a small one.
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

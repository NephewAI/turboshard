//! One pool with no limit, and one class of many units.

use super::parts::{UNITS, class, pool};
use crate::error::PlanError;
use crate::max::Max;
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::pool::Fleet;
use crate::time::Seconds;

/// One pool with no limit, and one class of many units.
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

//! The free runners each slot still has to give.

use super::RunnerPlacement;
use crate::routing::{PoolIndex, RoutingClass};

/// Free runners left per slot; none for a pool with no limit.
pub(super) struct SlotRoom(Vec<Option<u16>>);

impl SlotRoom {
    /// Every slot's free runners at the start.
    pub(super) fn from_placement(placement: &RunnerPlacement) -> Self {
        let slots = placement.slots.iter();
        Self(slots.map(|slot| slot.free.map(|free| free.0)).collect())
    }

    /// Whether a slot's fleet has a runner left to give.
    pub(super) fn has_room(&self, pool: PoolIndex) -> bool {
        match self.0.get(pool.0) {
            Some(Some(free)) => *free > 0,
            Some(None) => true,
            None => false,
        }
    }

    /// One runner from the class's best pool with room.
    pub(super) fn take_runner(
        &mut self,
        class: &RoutingClass,
    ) -> Option<PoolIndex> {
        let pool = class.best_pools().find(|pool| self.has_room(*pool))?;
        if let Some(Some(free)) = self.0.get_mut(pool.0) {
            *free = free.saturating_sub(1);
        }
        Some(pool)
    }
}

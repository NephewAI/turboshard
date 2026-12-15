//! The choice of the draft that takes a unit: a free draft up to the wall
//! target, or else the draft that finishes first.

use std::time::Duration;

use crate::runners::capabilities::CapabilitySet;
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

/// A draft's position and the draft.
type DraftSeat<'a, 'p> = (usize, &'a ShardDraft<'p>);

/// A unit being placed, with the capabilities that its finish estimates read.
pub(super) struct UnitFit<'a> {
    /// The unit being placed.
    pub(super) unit: &'a ShardUnit,
    /// The capabilities of the config.
    pub(super) caps: &'a CapabilitySet,
}

impl UnitFit<'_> {
    /// Estimates when the draft would finish with the unit, in seconds.
    fn estimate_finish(&self, draft: &ShardDraft<'_>) -> f64 {
        draft.estimate_finish_time(self.unit, self.caps)
    }

    /// Picks the position of the draft for the unit: the free draft that it
    /// fills best within the wall target, else the draft that finishes first.
    /// Free drafts are left out of the second choice when there is a target,
    /// because they have taken all they can.
    pub(super) fn choose_draft(
        &self,
        drafts: &[ShardDraft<'_>],
        wall: Option<Duration>,
    ) -> Option<usize> {
        wall.and_then(|target| self.find_free_fit(drafts, target))
            .or_else(|| self.find_balanced_fit(drafts, wall.is_some()))
    }

    /// Picks the free draft that the unit fills best without finishing after
    /// the target: the one that would finish last, the first on a tie.
    fn find_free_fit(
        &self,
        drafts: &[ShardDraft<'_>],
        target: Duration,
    ) -> Option<usize> {
        let fits = |(_, draft): &DraftSeat<'_, '_>| {
            draft.pool.cost.is_free()
                && self.estimate_finish(draft) <= target.as_secs_f64()
        };
        let fuller = |(a, x): &DraftSeat<'_, '_>,
                      (b, y): &DraftSeat<'_, '_>| {
            self.estimate_finish(x)
                .total_cmp(&self.estimate_finish(y))
                .then(b.cmp(a))
        };
        let seats = drafts.iter().enumerate();
        seats.filter(fits).max_by(fuller).map(|(at, _)| at)
    }

    /// Picks the draft that finishes earliest, the less loaded one on a tie,
    /// and leaves out the free drafts when `paid_only`.
    fn find_balanced_fit(
        &self,
        drafts: &[ShardDraft<'_>],
        paid_only: bool,
    ) -> Option<usize> {
        let open = |(_, draft): &DraftSeat<'_, '_>| {
            !(paid_only && draft.pool.cost.is_free())
        };
        let earlier = |(_, a): &DraftSeat<'_, '_>,
                       (_, b): &DraftSeat<'_, '_>| {
            self.estimate_finish(a)
                .total_cmp(&self.estimate_finish(b))
                .then(a.load.cmp(&b.load))
        };
        let seats = drafts.iter().enumerate();
        seats.filter(open).min_by(earlier).map(|(at, _)| at)
    }
}

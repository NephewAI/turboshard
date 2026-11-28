//! Filling the runners round by round.

use std::collections::{BTreeMap, BTreeSet};

use super::room::SlotRoom;
use super::tally::RunnerTally;
use super::wants::GroupWants;
use super::{PlacedRunners, RunnerPlacement};
use crate::error::{CommaList, PlanError};
use crate::max::MaxRunners;
use crate::names::JobGroup;
use crate::note::PlanNote;
use crate::pool::OnFull;
use crate::routing::{PoolIndex, RoutingClass};
use crate::runner_count::RunnerCount;

/// Round-by-round state of filling the runners.
pub(super) struct RunnerFiller<'a> {
    /// The placement being filled.
    placement: &'a RunnerPlacement,
    /// Runners each group may have.
    want: BTreeMap<JobGroup, usize>,
    /// Runners given so far.
    given: RunnerTally,
    /// What each slot has left to give.
    room: SlotRoom,
    /// Pools queued on.
    queued: BTreeSet<PoolIndex>,
    /// Warnings so far.
    notes: Vec<PlanNote>,
}

impl<'a> RunnerFiller<'a> {
    /// Starts with no runners, and works out what each group wants.
    pub(super) fn new(
        placement: &'a RunnerPlacement,
        cap: Option<MaxRunners>,
    ) -> Self {
        let wants = GroupWants::from_placement(placement, cap);
        Self {
            placement,
            want: wants.by_group,
            given: RunnerTally::with_classes(placement.classes.len()),
            room: SlotRoom::from_placement(placement),
            queued: BTreeSet::new(),
            notes: wants.notes,
        }
    }

    /// All pools full: the best pool's `on-full` queues one runner or fails.
    fn queue_runner(
        &mut self,
        class: &RoutingClass,
    ) -> Result<PoolIndex, PlanError> {
        let placement = self.placement;
        let best = class.first_choice;
        placement
            .find_slot(best)
            .filter(|slot| slot.pool.on_full == OnFull::Queue)
            .map(|slot| {
                self.queued.insert(best);
                self.notes.push(PlanNote::Queued {
                    pool: slot.pool.name.clone(),
                    group: class.group.clone(),
                });
                best
            })
            .ok_or_else(|| {
                let slots =
                    class.best_pools().filter_map(|at| placement.find_slot(at));
                let pools = slots.map(|slot| slot.pool.name.clone()).collect();
                PlanError::AllFleetsFull {
                    group: class.group.clone(),
                    pools: CommaList(pools),
                }
            })
    }

    /// Round one: every class gets a runner before any class gets a second.
    pub(super) fn give_first_runners(&mut self) -> Result<(), PlanError> {
        let placement = self.placement;
        let classes = &placement.classes;
        classes.iter().enumerate().try_for_each(|(at, class)| {
            let taken = self.room.take_runner(class);
            let pool = taken.map_or_else(|| self.queue_runner(class), Ok)?;
            self.given.give_runner(at, class, pool);
            Ok(())
        })
    }

    /// Whether a class can take another runner.
    fn wants_more(&self, at: usize, class: &RoutingClass) -> bool {
        let have = self.given.class_runners(at).unwrap_or(0);
        let used = self.given.group_runners(&class.group);
        let want = self.want.get(&class.group).copied().unwrap_or(0);
        have < class.units.len()
            && used < want
            && class.best_pools().any(|pool| self.room.has_room(pool))
    }

    /// Planned time per runner of a class so far.
    fn time_per_runner(&self, at: usize, class: &RoutingClass) -> f64 {
        let have = self.given.class_runners(at).unwrap_or(1);
        class.duration.to_f64()
            / f64::from(u32::try_from(have).unwrap_or(u32::MAX).max(1))
    }

    /// Round two: each further runner goes to the class with most time each.
    pub(super) fn give_more_runners(&mut self) {
        let placement = self.placement;
        std::iter::from_fn(|| {
            let classes = placement.classes.iter().enumerate();
            let (at, class) = classes
                .filter(|(at, class)| self.wants_more(*at, class))
                .max_by(|(a, x), (b, y)| {
                    self.time_per_runner(*a, x)
                        .total_cmp(&self.time_per_runner(*b, y))
                        .then(b.cmp(a))
                })?;
            let pool = self.room.take_runner(class)?;
            self.given.give_runner(at, class, pool);
            Some(())
        })
        .for_each(drop);
    }

    /// The finished placement.
    pub(super) fn finish_runners(self) -> PlacedRunners {
        let wanted = self
            .want
            .iter()
            .map(|(group, n)| (group.clone(), RunnerCount::from_shards(*n)))
            .collect();
        let slots = self.placement.slots.iter();
        let classes = self.placement.classes.iter();
        PlacedRunners {
            names: slots.map(|slot| slot.pool.name.clone()).collect(),
            groups: classes.map(|class| class.group.clone()).collect(),
            runners: self.given.into_runners(),
            wanted,
            queued: self.queued,
            notes: self.notes,
        }
    }
}

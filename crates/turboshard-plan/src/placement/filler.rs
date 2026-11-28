//! Filling the runners round by round.

use std::collections::{BTreeMap, BTreeSet};

use super::room::Room;
use super::tally::Tally;
use super::wants::Wants;
use super::{PlacedRunners, Placement};
use crate::error::{List, PlanError};
use crate::max::Max;
use crate::names::JobGroup;
use crate::note::Note;
use crate::pool::OnFull;
use crate::routing::{Class, PoolIndex};
use crate::runner_count::RunnerCount;

/// Round-by-round state of filling the runners.
pub(super) struct Filler<'a> {
    /// The placement being filled.
    placement: &'a Placement,
    /// Runners each group may have.
    want: BTreeMap<JobGroup, usize>,
    /// Runners given so far.
    given: Tally,
    /// What each slot has left to give.
    room: Room,
    /// Pools queued on.
    queued: BTreeSet<PoolIndex>,
    /// Warnings so far.
    notes: Vec<Note>,
}

impl<'a> Filler<'a> {
    /// Starts with no runners, and works out what each group wants.
    pub(super) fn new(placement: &'a Placement, cap: Option<Max>) -> Self {
        let wants = Wants::of(placement, cap);
        Self {
            placement,
            want: wants.by_group,
            given: Tally::of(placement.classes.len()),
            room: Room::of(placement),
            queued: BTreeSet::new(),
            notes: wants.notes,
        }
    }

    /// All pools full: the best pool's `on-full` queues one runner or fails.
    fn queue(&mut self, class: &Class) -> Result<PoolIndex, PlanError> {
        let placement = self.placement;
        let best = class.first_choice;
        let queues = placement
            .slot(best)
            .filter(|slot| slot.pool.on_full == OnFull::Queue);
        queues
            .map(|slot| {
                self.queued.insert(best);
                self.notes.push(Note::Queued {
                    pool: slot.pool.name.clone(),
                    group: class.group.clone(),
                });
                best
            })
            .ok_or_else(|| {
                let slots = class.pools().filter_map(|at| placement.slot(at));
                let pools = slots.map(|slot| slot.pool.name.clone()).collect();
                PlanError::AllFleetsFull {
                    group: class.group.clone(),
                    pools: List(pools),
                }
            })
    }

    /// Round one: every class gets a runner before any class gets a second.
    pub(super) fn first_runners(&mut self) -> Result<(), PlanError> {
        let placement = self.placement;
        let classes = &placement.classes;
        classes.iter().enumerate().try_for_each(|(at, class)| {
            let taken = self.room.take(class);
            let pool = taken.map_or_else(|| self.queue(class), Ok)?;
            self.given.give(at, class, pool);
            Ok(())
        })
    }

    /// Whether a class can take another runner.
    fn wants_more(&self, at: usize, class: &Class) -> bool {
        let have = self.given.class(at).unwrap_or(0);
        let used = self.given.group(&class.group);
        let want = self.want.get(&class.group).copied().unwrap_or(0);
        have < class.units.len()
            && used < want
            && class.pools().any(|pool| self.room.has_room(pool))
    }

    /// Planned time per runner of a class so far.
    fn per_runner(&self, at: usize, class: &Class) -> f64 {
        let have = self.given.class(at).unwrap_or(1);
        class.duration.to_f64()
            / f64::from(u32::try_from(have).unwrap_or(u32::MAX).max(1))
    }

    /// Round two: each further runner goes to the class with most time each.
    pub(super) fn more_runners(&mut self) {
        let placement = self.placement;
        std::iter::from_fn(|| {
            let classes = placement.classes.iter().enumerate();
            let (at, class) = classes
                .filter(|(at, class)| self.wants_more(*at, class))
                .max_by(|(a, x), (b, y)| {
                    self.per_runner(*a, x)
                        .total_cmp(&self.per_runner(*b, y))
                        .then(b.cmp(a))
                })?;
            let pool = self.room.take(class)?;
            self.given.give(at, class, pool);
            Some(())
        })
        .for_each(drop);
    }

    /// The finished placement.
    pub(super) fn finish(self) -> PlacedRunners {
        let wanted = self
            .want
            .iter()
            .map(|(group, wanted)| (group.clone(), RunnerCount::of(*wanted)))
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

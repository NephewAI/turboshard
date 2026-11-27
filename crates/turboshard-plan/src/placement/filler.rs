//! Filling the runners round by round.

use std::collections::{BTreeMap, BTreeSet};

use super::fleets::Fleets;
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
    /// Runners each group has so far.
    used: Tally,
    /// What each slot has left to give.
    fleets: Fleets,
    /// Each class's runners so far.
    runners: Vec<Vec<PoolIndex>>,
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
            used: Tally::default(),
            fleets: Fleets::of(placement),
            runners: placement.classes.iter().map(|_| Vec::new()).collect(),
            queued: BTreeSet::new(),
            notes: wants.notes,
        }
    }

    /// Every pool is a full fixed fleet, so the best pool's `on-full` decides.
    fn queue(&mut self, class: &Class) -> Result<PoolIndex, PlanError> {
        let best = class.first_choice;
        let slot = self.placement.slot(best);
        if slot.is_some_and(|slot| slot.pool.on_full == OnFull::Queue) {
            self.queued.insert(best);
            let pool =
                slot.map(|slot| slot.pool.name.clone()).unwrap_or_default();
            self.notes.push(Note::Queued {
                pool,
                group: class.group.clone(),
            });
            return Ok(best);
        }
        let names = class.pools().filter_map(|pool| self.placement.slot(pool));
        let pools = names.map(|slot| slot.pool.name.clone()).collect();
        Err(PlanError::AllFleetsFull {
            group: class.group.clone(),
            pools: List(pools),
        })
    }

    /// Round one: every class gets a runner before any class gets a second.
    pub(super) fn first_runners(&mut self) -> Result<(), PlanError> {
        for (at, class) in self.placement.classes.iter().enumerate() {
            let pool = match self.fleets.take(class) {
                Some(pool) => pool,
                None => self.queue(class)?,
            };
            if let Some(runners) = self.runners.get_mut(at) {
                runners.push(pool);
            }
            self.used.add(&class.group);
        }
        Ok(())
    }

    /// Whether a class can take another runner.
    fn wants_more(&self, at: usize, class: &Class) -> bool {
        let have = self.runners.get(at).map_or(0, Vec::len);
        let used = self.used.of(&class.group);
        let want = self.want.get(&class.group).copied().unwrap_or(0);
        have < class.units.len()
            && used < want
            && class.pools().any(|pool| self.fleets.has_room(pool))
    }

    /// Planned time per runner of a class so far.
    fn per_runner(&self, at: usize, class: &Class) -> f64 {
        let have = self.runners.get(at).map_or(1, Vec::len);
        class.duration.to_f64()
            / f64::from(u32::try_from(have).unwrap_or(u32::MAX).max(1))
    }

    /// Round two: each further runner goes to the class with most time each.
    pub(super) fn more_runners(&mut self) {
        loop {
            let classes = self.placement.classes.iter().enumerate();
            let next = classes
                .filter(|(at, class)| self.wants_more(*at, class))
                .max_by(|(a, x), (b, y)| {
                    self.per_runner(*a, x)
                        .total_cmp(&self.per_runner(*b, y))
                        .then(b.cmp(a))
                });
            let Some((at, class)) = next else { return };
            let pool = self.fleets.take(class);
            let Some(pool) = pool else { return };
            if let Some(runners) = self.runners.get_mut(at) {
                runners.push(pool);
            }
            self.used.add(&class.group);
        }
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
            runners: self.runners,
            wanted,
            queued: self.queued,
            notes: self.notes,
        }
    }
}

//! Runner placement: which pool each runner of each routing class comes from.

mod group_wants;
mod more_rounds;
mod queueing;
mod runner_rounds;

use std::collections::{BTreeMap, BTreeSet};

use crate::error::PlanError;
use crate::names::{JobGroup, PoolName};
use crate::plan_note::PlanNote;
use crate::request::plan::PlanRequest;
use crate::runners::count::RunnerCount;
use crate::runners::pool::{FleetKind, RunnerPool};
use crate::runners::routing::RoutingClass;

#[cfg(test)]
mod placed_tests;

/// The result of placing runners: the pool of each class's runners, what each
/// group wanted, and warnings.
pub(crate) struct PlacedRunners {
    /// For each class, the index of the pool that each of its runners comes
    /// from.
    pub(crate) runners: Vec<Vec<usize>>,
    /// What each group's formula wanted, held within the group's cap.
    pub(crate) wanted: BTreeMap<JobGroup, RunnerCount>,
    /// The warnings that placement raised, such as a queued fleet.
    pub(crate) notes: Vec<PlanNote>,
}

/// Tracks the runners given so far and the free runners that each pool has
/// left.
struct ShardPlacer<'a> {
    /// The routing classes, fewest eligible pools first.
    classes: &'a [RoutingClass],
    /// The profile's pools, in config order.
    pools: &'a [RunnerPool],
    /// The fixed-fleet pools with no runner online.
    offline: &'a BTreeSet<PoolName>,
    /// The free runners left in each pool, or `None` for a pool with no limit.
    room: Vec<Option<u16>>,
    /// The pool index of each runner that each class has received so far.
    given: Vec<Vec<usize>>,
    /// The pool index of each runner that each class has queued so far.
    waiting: Vec<Vec<usize>>,
    /// The warnings raised so far.
    notes: Vec<PlanNote>,
}

impl PlacedRunners {
    /// Gives each class one runner, then gives the remaining runners where the
    /// groups want them, from free runners first and then from the queues.
    pub(crate) fn place_runners(
        classes: &[RoutingClass],
        request: &PlanRequest,
    ) -> Result<Self, PlanError> {
        let (pools, free) = (request.pools.as_slice(), &request.free);
        let room = pools.iter().map(|pool| {
            let free = free.get(&pool.name).map_or(0, |free| free.0);
            (pool.fleet == FleetKind::Fixed).then_some(free)
        });
        let mut placer = ShardPlacer {
            classes,
            pools,
            offline: &request.offline,
            room: room.collect(),
            given: classes.iter().map(|_| Vec::new()).collect(),
            waiting: classes.iter().map(|_| Vec::new()).collect(),
            notes: Vec::new(),
        };
        let want = placer.group_wants(request)?;
        placer.give_first_runners()?;
        placer.give_more_runners(&want);
        placer.queue_more_runners(&want);
        let counted = want
            .into_iter()
            .map(|(group, n)| (group, RunnerCount::from(n)));
        Ok(Self {
            runners: placer.given,
            wanted: counted.collect(),
            notes: placer.notes,
        })
    }

    /// Counts the runners that the classes of one group took.
    pub(crate) fn count_group_runners(
        &self,
        classes: &[RoutingClass],
        group: &JobGroup,
    ) -> usize {
        let own = classes.iter().zip(&self.runners);
        own.filter(|(class, _)| class.group == *group)
            .map(|(_, runners)| runners.len())
            .sum()
    }
}

impl ShardPlacer<'_> {
    /// Returns whether a pool's fleet has a runner left to give.
    pub(super) fn has_room(&self, pool: usize) -> bool {
        self.room
            .get(pool)
            .is_some_and(|room| room.is_none_or(|n| n > 0))
    }

    /// Returns whether a pool's fleet has no runner online.
    pub(super) fn is_offline(&self, pool: usize) -> bool {
        self.pools
            .get(pool)
            .is_some_and(|pool| self.offline.contains(&pool.name))
    }

    /// Takes one runner from the class's best pool that has room, and returns
    /// that pool's index.
    pub(super) fn take_runner(
        &mut self,
        class: &RoutingClass,
    ) -> Option<usize> {
        let pool = class.pools.iter().copied().find(|at| self.has_room(*at))?;
        let left = self.room.get_mut(pool).and_then(Option::as_mut);
        if let Some(left) = left {
            *left = left.saturating_sub(1);
        }
        Some(pool)
    }
}

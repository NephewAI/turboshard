//! Placement: which pool each runner of each class comes from.

mod group_wants;
mod runner_rounds;

use std::collections::BTreeMap;

use crate::free_fleet::FreeRunners;
use crate::max_runners::MaxRunners;
use crate::names::{JobGroup, PoolName};
use crate::plan_error::{CommaList, PlanError};
use crate::plan_note::PlanNote;
use crate::routing_class::RoutingClass;
use crate::runner_count::RunnerCount;
use crate::runner_pool::{FleetKind, OnFull, RunnerPool};
use crate::shard_count::ShardCount;

/// The runners placed for each class, what each group wanted, and warnings.
pub(crate) struct PlacedRunners {
    /// Each class's runners, by pool.
    pub(crate) runners: Vec<Vec<usize>>,
    /// What each group's formula wanted, within its cap.
    pub(crate) wanted: BTreeMap<JobGroup, RunnerCount>,
    /// Warnings.
    pub(crate) notes: Vec<PlanNote>,
}

/// Runners given so far, and the free runners each pool has left.
struct ShardPlacer<'a> {
    /// The classes, fewest eligible pools first.
    classes: &'a [RoutingClass],
    /// The profile's pools, in config order.
    pools: &'a [RunnerPool],
    /// Free runners left per pool; none for a pool with no limit.
    room: Vec<Option<u16>>,
    /// Each class's runners so far.
    given: Vec<Vec<usize>>,
    /// Warnings so far.
    notes: Vec<PlanNote>,
}

impl PlacedRunners {
    /// Gives each class a runner, then the rest where the groups want them.
    pub(crate) fn place_runners(
        classes: &[RoutingClass],
        pools: &[RunnerPool],
        free: &BTreeMap<PoolName, FreeRunners>,
        cap: Option<MaxRunners>,
        shards: ShardCount,
    ) -> Result<Self, PlanError> {
        let room = pools.iter().map(|pool| {
            let free = free.get(&pool.name).map_or(0, |free| free.0);
            (pool.fleet == FleetKind::Fixed).then_some(free)
        });
        let mut placer = ShardPlacer {
            classes,
            pools,
            room: room.collect(),
            given: classes.iter().map(|_| Vec::new()).collect(),
            notes: Vec::new(),
        };
        let want = placer.group_wants(cap, shards)?;
        placer.give_first_runners()?;
        placer.give_more_runners(&want);
        let counted = want
            .into_iter()
            .map(|(group, n)| (group, RunnerCount::from_shards(n)));
        Ok(Self {
            runners: placer.given,
            wanted: counted.collect(),
            notes: placer.notes,
        })
    }

    /// The runners a group's classes took.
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
    /// Whether a pool's fleet has a runner left to give.
    fn has_room(&self, pool: usize) -> bool {
        self.room
            .get(pool)
            .is_some_and(|room| room.is_none_or(|n| n > 0))
    }

    /// One runner from the class's best pool with room.
    fn take_runner(&mut self, class: &RoutingClass) -> Option<usize> {
        let pool = class.pools.iter().copied().find(|at| self.has_room(*at))?;
        let left = self.room.get_mut(pool).and_then(Option::as_mut);
        if let Some(left) = left {
            *left = left.saturating_sub(1);
        }
        Some(pool)
    }

    /// All pools full: the best pool's `on-full` queues one runner or fails.
    fn queue_runner(
        &mut self,
        class: &RoutingClass,
    ) -> Result<usize, PlanError> {
        let takes_queue = |pool: &&RunnerPool| pool.on_full == OnFull::Queue;
        let best = class.pools.first().copied();
        let waiting = best.and_then(|at| {
            let pool = self.pools.get(at).filter(takes_queue)?;
            let group = class.group.clone();
            Some((
                at,
                PlanNote::Queued {
                    pool: pool.name.clone(),
                    group,
                },
            ))
        });
        waiting
            .map(|(at, note)| {
                self.notes.push(note);
                at
            })
            .ok_or_else(|| {
                let at = class.pools.iter();
                let pools = at.filter_map(|at| self.pools.get(*at));
                let named = pools.map(|pool| pool.name.clone()).collect();
                PlanError::AllFleetsFull {
                    group: class.group.clone(),
                    pools: CommaList(named),
                }
            })
    }
}

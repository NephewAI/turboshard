//! Queueing: which fixed fleet a runner waits on when its class's pools are
//! full.

use super::ShardPlacer;
use crate::error::PlanError;
use crate::plan_note::PlanNote;
use crate::runners::pool::OnFull;
use crate::runners::routing::RoutingClass;

impl ShardPlacer<'_> {
    /// Picks the pool that the class at index `at` queues its next runner on:
    /// the one of its `on-full: queue` pools with the fewest queued runners,
    /// the earlier on a tie. A class whose best pool does not queue has none.
    fn pick_queue_pool(
        &self,
        at: usize,
        class: &RoutingClass,
    ) -> Option<usize> {
        let takes_queue = |pool: &usize| {
            self.pools
                .get(*pool)
                .is_some_and(|pool| pool.on_full == OnFull::Queue)
        };
        let own = self.waiting.get(at);
        let count_waiting = |pool: &usize| {
            own.map_or(0, |own| own.iter().filter(|p| *p == pool).count())
        };
        class.pools.first().filter(|pool| takes_queue(pool))?;
        class
            .pools
            .iter()
            .copied()
            .filter(takes_queue)
            .min_by_key(count_waiting)
    }

    /// Queues a runner for the class at index `at`, whose pools are all full,
    /// and returns its pool, or fails when the class cannot queue.
    pub(super) fn queue_runner(
        &mut self,
        at: usize,
        class: &RoutingClass,
    ) -> Result<usize, PlanError> {
        let chosen = self.pick_queue_pool(at, class);
        let pools = self.pools;
        let note = chosen.and_then(|pool| pools.get(pool)).map(|pool| {
            PlanNote::Queued {
                pool: pool.name.clone(),
                group: class.group.clone(),
            }
        });
        let fresh = note.filter(|note| !self.notes.contains(note));
        self.notes.extend(fresh);
        chosen
            .inspect(|pool| {
                self.waiting
                    .get_mut(at)
                    .into_iter()
                    .for_each(|own| own.push(*pool));
            })
            .ok_or_else(|| {
                let at = class.pools.iter();
                let pools = at.filter_map(|at| self.pools.get(*at));
                let named = pools.map(|pool| pool.name.clone()).collect();
                PlanError::AllFleetsFull {
                    group: class.group.clone(),
                    pools: named,
                }
            })
    }
}

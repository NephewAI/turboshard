//! Queueing: which fixed fleet a runner waits on when its class's pools are
//! full.

use super::ShardPlacer;
use crate::error::PlanError;
use crate::names::PoolName;
use crate::plan_note::PlanNote;
use crate::runners::pool::OnFull;
use crate::runners::routing::RoutingClass;

impl ShardPlacer<'_> {
    /// Picks the pool that the class at index `at` queues its next runner on:
    /// the one of its online `on-full: queue` pools with the fewest queued
    /// runners, the earlier on a tie. When all of them are offline, the
    /// class's best queueing pool. A class whose best pool does not queue has
    /// none.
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
        let order = |pool: &usize| {
            let offline = self.is_offline(*pool);
            let waiting = count_waiting(pool);
            (offline, waiting.saturating_mul(usize::from(!offline)))
        };
        class.pools.first().filter(|pool| takes_queue(pool))?;
        let queueing = class.pools.iter().copied().filter(takes_queue);
        queueing.min_by_key(order)
    }

    /// Lists the warnings for a queue choice: the offline queueing pools that
    /// were skipped, or all of them when the choice is itself offline.
    fn note_offline_pools(
        &self,
        class: &RoutingClass,
        chosen: usize,
    ) -> Vec<PlanNote> {
        let named = |pool: &usize| {
            self.pools
                .get(*pool)
                .filter(|pool| pool.on_full == OnFull::Queue)
                .filter(|pool| self.offline.contains(&pool.name))
                .map(|pool| pool.name.clone())
        };
        let offline: Vec<PoolName> =
            class.pools.iter().filter_map(named).collect();
        if self.is_offline(chosen) {
            vec![PlanNote::OfflineQueued {
                group: class.group.clone(),
                pools: offline,
            }]
        } else {
            offline
                .into_iter()
                .map(|pool| PlanNote::OfflineSkipped { pool })
                .collect()
        }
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
        let offline = chosen.map(|pool| self.note_offline_pools(class, pool));
        let notes = note.into_iter().chain(offline.into_iter().flatten());
        let fresh: Vec<PlanNote> =
            notes.filter(|note| !self.notes.contains(note)).collect();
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

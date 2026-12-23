//! Queueing: which fixed fleet a runner waits on when its class's pools are
//! full.

use super::ShardPlacer;
use crate::error::PlanError;
use crate::names::PoolName;
use crate::plan_note::PlanNote;
use crate::runners::pool::OnFull;
use crate::runners::routing::RoutingClass;

impl ShardPlacer<'_> {
    /// Estimates how long the next runner that queues on the pool at index
    /// `at` waits, from the jobs ahead of it, the fleet's online runners and
    /// how much longer the pool takes for a job than the reference runner.
    fn estimate_queue_wait(&self, at: usize) -> f64 {
        let ahead = self.waiting.iter().filter(|pool| **pool == at).count();
        let wait = self.fleets.get(at).map(|fleet| fleet.estimate_wait(ahead));
        let pool = self.pools.get(at);
        let factor = pool.map(|pool| f64::from(pool.shard.time_factor));
        wait.zip(factor)
            .map_or(f64::INFINITY, |(wait, factor)| wait * factor)
    }

    /// Picks the pool that the class queues its next runner on: the one of its
    /// `on-full: queue` pools that would start it soonest, the earlier on a
    /// tie. When all of them are offline, that is the class's best queueing
    /// pool. A class whose best pool does not queue has none.
    fn pick_queue_pool(&self, class: &RoutingClass) -> Option<usize> {
        let takes_queue = |pool: &usize| {
            self.pools
                .get(*pool)
                .is_some_and(|pool| pool.on_full == OnFull::Queue)
        };
        class.pools.first().filter(|pool| takes_queue(pool))?;
        let queueing = class.pools.iter().copied().filter(takes_queue);
        queueing.min_by(|a, b| {
            self.estimate_queue_wait(*a)
                .total_cmp(&self.estimate_queue_wait(*b))
        })
    }

    /// Lists the warnings for a queue choice: the offline queueing pools that
    /// were skipped, or all of them when the choice is itself offline.
    fn note_offline_pools(
        &self,
        class: &RoutingClass,
        chosen: usize,
    ) -> Vec<PlanNote> {
        let named = |at: &usize| {
            self.pools
                .get(*at)
                .filter(|pool| pool.on_full == OnFull::Queue)
                .filter(|_| self.is_offline(*at))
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

    /// Queues a runner for the class, whose pools are all full, and returns
    /// its pool, or fails when the class cannot queue.
    pub(super) fn queue_runner(
        &mut self,
        class: &RoutingClass,
    ) -> Result<usize, PlanError> {
        let chosen = self.pick_queue_pool(class);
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
        self.waiting.extend(chosen);
        chosen.ok_or_else(|| {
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

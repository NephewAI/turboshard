//! Helpers that report how a plan used its pools.

use crate::names::PoolName;
use crate::plan_note::PlanNote;
use crate::runners::count::RunnerCount;
use crate::shards::plan::ShardPlan;

impl ShardPlan {
    /// Returns whether the plan queued shards on a full fixed fleet.
    pub(crate) fn queues_on(&self, pool: &PoolName) -> bool {
        let at_pool = |note: &PlanNote| match note {
            PlanNote::Queued { pool: on, .. } => on == pool,
            PlanNote::MatrixFull { .. } => false,
        };
        self.notes.iter().any(at_pool)
    }

    /// Returns the shards that the plan sent to a pool.
    pub(crate) fn shards_on(&self, pool: &str) -> RunnerCount {
        let used = self.pools.iter().find(|used| used.name.0 == pool);
        used.map_or_else(RunnerCount::default, |used| used.shards)
    }
}

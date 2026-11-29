//! A pool's fleet probe, and the pool as the planner sees it.

use turboshard_plan::{FleetKind, PoolName};

use crate::capacity::RunnerCapacity;
use crate::model::PoolConfig;

/// A fixed fleet to probe before planning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetProbe<'a> {
    /// The pool.
    pub pool: &'a PoolName,
    /// How it is counted.
    pub capacity: &'a RunnerCapacity,
}

impl PoolConfig {
    /// The pool as the planner sees it.
    pub(super) fn to_runner_pool(
        &self,
        name: &PoolName,
    ) -> turboshard_plan::RunnerPool {
        turboshard_plan::RunnerPool {
            name: name.clone(),
            group: self.group.clone(),
            runs_on: self.runs_on.clone(),
            has: self.has.clone(),
            refuses: self.refuses.clone(),
            fleet: if self.capacity.is_some() {
                FleetKind::Fixed
            } else {
                FleetKind::Unlimited
            },
            on_full: self.on_full,
            priority: self.priority,
            cost: self.cost,
            shard: self.shard,
        }
    }
}

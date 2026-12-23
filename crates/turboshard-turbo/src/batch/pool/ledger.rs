//! What the pools know, and which pool starts its batch next.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use turboshard_plan::{BatchDefinition, TaskKey, TaskName};

use super::decision::{PoolCounts, PoolRelease};
use super::dependents::TaskDependents;
use super::waiting::{NextRelease, Pool};

/// The pools, their members and the tasks that failed.
pub(super) struct PoolLedger {
    /// The definition of each member.
    pub(super) members: BTreeMap<TaskKey, Arc<BatchDefinition>>,
    /// The tasks that wait on each task.
    pub(super) dependents: TaskDependents,
    /// The pools that hold members, by task name.
    pub(super) pools: BTreeMap<TaskName, Pool>,
    /// The members that joined a pool.
    pub(super) arrived: BTreeSet<TaskKey>,
    /// The tasks whose command or setup failed.
    pub(super) failed: BTreeSet<TaskKey>,
    /// The batch of each released member that no slot took yet.
    pub(super) released: BTreeMap<TaskKey, u32>,
    /// The number the next released batch gets.
    pub(super) next_batch: u32,
}

impl PoolLedger {
    /// Collects the members that cannot join a pool: those that wait on a
    /// failed task or on a member that waits in a pool.
    fn collect_blocked(&self) -> BTreeSet<TaskKey> {
        let pooled = self
            .pools
            .values()
            .flat_map(|pool| pool.held.iter().map(|waiter| &waiter.task));
        self.dependents
            .collect_downstream(self.failed.iter().chain(pooled))
    }

    /// Counts the members of `name` that may still join its pool.
    fn count_coming(
        &self,
        name: &TaskName,
        blocked: &BTreeSet<TaskKey>,
    ) -> u16 {
        let coming = self.members.keys().filter(|task| {
            task.task == *name
                && !self.arrived.contains(*task)
                && !blocked.contains(*task)
        });
        u16::try_from(coming.count()).unwrap_or(u16::MAX)
    }

    /// Finds the pool whose batch starts next given `idle` slots that no ready
    /// task can use: a full or exhausted pool before an idle one, the best
    /// priority first.
    pub(super) fn find_release(&self, idle: usize) -> Option<NextRelease> {
        let blocked =
            (!self.pools.is_empty()).then(|| self.collect_blocked())?;
        let idle_slots = u8::try_from(idle).unwrap_or(u8::MAX);
        let due = self.pools.iter().filter_map(|(name, pool)| {
            let counts = PoolCounts {
                waiting: u16::try_from(pool.held.len()).unwrap_or(u16::MAX),
                max_members: pool.definition.max_members,
                coming: self.count_coming(name, &blocked),
                idle_slots,
            };
            let best = pool
                .held
                .iter()
                .min_by(|a, b| a.priority.total_cmp(&b.priority))?;
            counts.decide_release().map(|why| NextRelease {
                name: name.clone(),
                why,
                first: best.task.clone(),
                best: best.priority,
            })
        });
        due.min_by(|a, b| {
            (a.why == PoolRelease::Idle)
                .cmp(&(b.why == PoolRelease::Idle))
                .then(a.best.total_cmp(&b.best))
        })
    }
}

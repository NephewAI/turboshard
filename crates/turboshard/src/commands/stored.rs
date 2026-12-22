//! The run key and the stored plan that the commands share through a cache
//! that every job of the run reaches.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use turboshard_plan::{
    MatrixEntry, PlanLocation, PlanStore, PoolName, RoutedShard, ShardList,
    TaskHash, TaskKey,
};
use turboshard_turbo::RunKey;

mod actions_cache;
mod choice;
mod plan_caches;
mod shard_entry;
mod trace_store;

pub(crate) use self::plan_caches::PlanCache;
pub(crate) use self::trace_store::PartLimits;
pub use self::trace_store::{RecentShards, TraceStore, UploadTally};

use crate::environment::ProcessEnvironment;

/// # Planned Task Hash
///
/// A task that the plan schedules, paired with the hash turbo computed for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedHash {
    /// The identifier of the planned task.
    pub id: TaskKey,
    /// The task's hash, or `None` when turbo computed none.
    pub hash: Option<TaskHash>,
}

/// # Stored Plan
///
/// The parts of `plan.json` that the gate and the next plan read back from the
/// cache.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlan {
    /// Every shard in the plan, as it appears in the job matrices.
    pub shards: Vec<MatrixEntry>,
    /// With `defer-to`, the shards to run if the other run fails, as they
    /// appear in the `left` output. Empty means that no tasks are deferred.
    #[serde(default)]
    pub left: Vec<MatrixEntry>,
    /// The hash of every task in the graph, whether the remote cache hits or
    /// misses.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The tasks the plan schedules, each with the hash it runs at.
    pub tasks: Vec<PlannedHash>,
}

impl StoredPlan {
    /// Finds the full entry that a routed shard stands for, or `None` when the
    /// plan holds no such shard.
    pub(crate) fn find_entry(
        &self,
        shard: &RoutedShard,
    ) -> Option<&MatrixEntry> {
        let list = match shard.list {
            ShardList::Shards => &self.shards,
            ShardList::Left => &self.left,
        };
        list.iter().find(|entry| shard.is_routing(entry))
    }

    /// Finds the pool of the first shard that ran the task, or `None` when no
    /// shard did, as when the task hit the cache.
    pub(crate) fn find_pool(&self, task: &TaskKey) -> Option<&PoolName> {
        let ran =
            |shard: &&MatrixEntry| shard.tasks.iter().any(|t| t.id == *task);
        self.shards.iter().find(ran).map(|shard| &shard.pool)
    }
}

impl ProcessEnvironment {
    /// Builds where this run attempt's plan from this step is stored.
    pub(crate) fn build_plan_location(&self, store: PlanStore) -> PlanLocation {
        PlanLocation {
            attempt: self.guaranteed.run_attempt,
            step: self.guaranteed.step.clone(),
            store,
        }
    }

    /// Builds the key of the plan of this run that `plan` locates.
    pub(crate) fn build_run_key_at(&self, plan: &PlanLocation) -> RunKey {
        let run = &self.guaranteed;
        RunKey {
            repository: run.repository.clone(),
            run: run.run_id,
            attempt: plan.attempt,
            step: plan.step.clone(),
        }
    }
}

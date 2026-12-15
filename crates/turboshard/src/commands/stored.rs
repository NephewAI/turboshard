//! The run key and the stored plan that the commands share through the Actions
//! cache.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use turboshard_plan::{MatrixEntry, PoolName, TaskHash, TaskKey};
use turboshard_turbo::RunKey;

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
    /// The hash of every task in the graph, whether the remote cache hits or
    /// misses.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The tasks the plan schedules, each with the hash it runs at.
    pub tasks: Vec<PlannedHash>,
}

impl StoredPlan {
    /// Finds the pool of the first shard that ran the task, or `None` when no
    /// shard did, as when the task hit the cache.
    pub(crate) fn find_pool(&self, task: &TaskKey) -> Option<&PoolName> {
        let ran =
            |shard: &&MatrixEntry| shard.tasks.iter().any(|t| t.id == *task);
        self.shards.iter().find(ran).map(|shard| &shard.pool)
    }
}

impl ProcessEnvironment {
    /// Builds the key of this run attempt.
    pub(crate) fn run_key(&self) -> RunKey {
        let run = &self.guaranteed;
        RunKey {
            repository: run.repository.clone(),
            run: run.run_id,
            attempt: run.run_attempt,
        }
    }
}

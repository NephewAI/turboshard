//! What a run stores in the cache: its key and the parts of `plan.json`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};
use turboshard_turbo::RunKey;

use crate::environment::ProcessEnvironment;

/// The run variable that is unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't set: this isn't a GitHub Actions step")]
pub struct MissingRunVariableError(pub &'static str);

/// A planned task's id and hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedHash {
    /// The task.
    pub id: TaskKey,
    /// Its hash, when turbo has one.
    pub hash: Option<TaskHash>,
}

/// The parts of `plan.json` the gate and the planner read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlan {
    /// Every shard the plan made.
    pub shards: Vec<MatrixEntry>,
    /// Every task's hash in the graph, hit or miss.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The tasks it plans, each with the hash it runs at.
    pub tasks: Vec<PlannedHash>,
}

impl ProcessEnvironment {
    /// This attempt's key, or the variable the runner didn't set.
    pub(crate) fn run_key(&self) -> Result<RunKey, MissingRunVariableError> {
        let (run, missing) = (&self.run, MissingRunVariableError);
        Ok(RunKey {
            repository: run
                .repository
                .clone()
                .ok_or(missing("GITHUB_REPOSITORY"))?,
            run: run.run_id.ok_or(missing("GITHUB_RUN_ID"))?,
            attempt: run.run_attempt.ok_or(missing("GITHUB_RUN_ATTEMPT"))?,
        })
    }
}

//! The run key and the stored plan that the commands share through the Actions
//! cache.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};
use turboshard_turbo::RunKey;

use crate::environment::ProcessEnvironment;

/// # Missing Run Variable Error
///
/// A GitHub Actions run variable, such as `GITHUB_RUN_ID`, that the runner did
/// not set. It holds the variable's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't set: this isn't a GitHub Actions step")]
pub struct MissingRunVariableError(pub &'static str);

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

impl ProcessEnvironment {
    /// Builds the key of this run attempt, or names the run variable that the
    /// runner did not set.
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

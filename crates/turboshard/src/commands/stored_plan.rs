//! The parts of `plan.json` that the commands read back.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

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

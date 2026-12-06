//! Plans read back from the cache: what they hash and what they run.

use std::collections::BTreeMap;

use serde::Deserialize;
use turboshard_plan::{TaskHash, TaskKey};

use crate::actions::api::recent::RunRef;

/// A run's plan: the hash of every task in its graph.
#[derive(Debug, Clone, Default, Deserialize)]
pub(in crate::commands::plan) struct RecentPlan {
    /// Every task's hash, hit or miss.
    #[serde(default)]
    pub(in crate::commands::plan) hashes: BTreeMap<TaskKey, TaskHash>,
}

/// A plan found for a recent run.
#[derive(Debug, Clone)]
pub(in crate::commands::plan) struct FoundRecentPlan {
    /// The run it belongs to.
    pub(in crate::commands::plan) run: RunRef,
    /// What it holds.
    pub(in crate::commands::plan) plan: RecentPlan,
}

/// A run's plan, for what it runs.
#[derive(Debug, Clone, Default, Deserialize)]
pub(in crate::commands::plan) struct RunsPlan {
    /// The tasks it plans, each with the hash it runs at.
    #[serde(default)]
    pub(in crate::commands::plan) tasks: Vec<PlannedHash>,
}

/// A planned task's id and hash.
#[derive(Debug, Clone, Deserialize)]
pub(in crate::commands::plan) struct PlannedHash {
    /// The task.
    pub(in crate::commands::plan) id: TaskKey,
    /// Its hash, when turbo has one.
    pub(in crate::commands::plan) hash: Option<TaskHash>,
}

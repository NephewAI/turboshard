//! The matrix types that a workflow's shard job reads: entries, tasks and
//! capability flags.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};

use crate::names::{
    CapName, EnvVar, JobGroup, PoolName, Rendered, ShardName, TaskHash,
};
use crate::runners::pool::RenderedRunsOn;
use crate::runners::profile::{
    CpuCount, RunnerRam, TaskConcurrency, TaskWorkers,
};
use crate::shards::context::ShardIndex;
use crate::tasks::input::{TaskHashParts, TaskKey};

/// # Capability Flag
///
/// A boolean in a matrix entry that says whether a shard needs or has a
/// capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum CapFlag {
    /// The shard does not need or have the capability.
    Off,
    /// The shard needs or has the capability.
    On,
}

impl From<bool> for CapFlag {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

impl From<CapFlag> for bool {
    fn from(flag: CapFlag) -> Self {
        flag == CapFlag::On
    }
}

/// # Task Promotion
///
/// Whether a task starts before the ready tasks that are not promoted, whatever
/// their ranks. The variants run from the last to start to the first.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
)]
#[serde(from = "bool", into = "bool")]
pub enum TaskPromotion {
    /// The task starts by its rank alone.
    #[default]
    Regular,
    /// The task starts before every ready task that is regular.
    Promoted,
}

impl From<bool> for TaskPromotion {
    fn from(promoted: bool) -> Self {
        if promoted {
            Self::Promoted
        } else {
            Self::Regular
        }
    }
}

impl From<TaskPromotion> for bool {
    fn from(promotion: TaskPromotion) -> Self {
        promotion == TaskPromotion::Promoted
    }
}

/// # Matrix Task
///
/// One task of a shard, with its id, rank, promotion, hash and overlay
/// environment.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixTask {
    /// The task's id in `package#task` form.
    pub id: TaskKey,
    /// The task's upward rank, in whole seconds: its own planned time plus
    /// the largest rank among the planned tasks that wait for it. Among ready
    /// tasks of one promotion, `run` starts the highest rank first.
    #[serde_as(as = "DurationSeconds")]
    pub rank: Duration,
    /// Whether the task starts before every regular task, because it is
    /// likely to fail and cheap to run. A matrix without the key says regular.
    #[serde(default)]
    pub promotion: TaskPromotion,
    /// The plan's hash for the task. It is `None` when the task has no hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<TaskHash>,
    /// The components of the plan's hash, which the shard compares with its own
    /// to name what differs when the hashes do. `None` means that turbo gave
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<TaskHashParts>,
    /// Overlay environment variables for this task only. Empty means that no
    /// overlay applies.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
}

/// # Matrix Entry
///
/// One shard as the stored plan holds it and `run` reads it: its name, its
/// runner, its capabilities, its environment and its tasks.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixEntry {
    /// The shard's display name, such as `linux 3/33 · trx`.
    pub name: ShardName,
    /// The job group whose matrix holds the shard.
    pub group: JobGroup,
    /// The position of the shard in its group, counting from 1.
    pub index: ShardIndex,
    /// The pool that the shard runs on.
    pub pool: PoolName,
    /// The job's `runs-on`, rendered for this shard.
    #[serde(rename = "runs-on")]
    pub runs_on: RenderedRunsOn,
    /// The vcpus of the shard's runner.
    pub cpus: CpuCount,
    /// The memory that the shard's tasks can hold together, in gigabytes.
    pub ram: RunnerRam,
    /// The number of tasks that the runner runs at once.
    pub concurrency: TaskConcurrency,
    /// The number of test-runner workers that each task gets.
    pub workers: TaskWorkers,
    /// The shard's total planned time on its pool, in whole seconds: each
    /// task's planned time scaled by the pool's time factor.
    #[serde_as(as = "DurationSeconds")]
    pub seconds: Duration,
    /// One flag per setup capability, which says whether the shard needs it.
    pub needs: BTreeMap<CapName, CapFlag>,
    /// One flag per capability that the pool has, either as a host or as a
    /// setup it already provides.
    pub has: BTreeMap<CapName, CapFlag>,
    /// The config's run-wide `env`, rendered for this shard. Empty means that
    /// it sets none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
    /// The sparse-checkout patterns for the shard's job, one per line, as the
    /// `sparse-checkout` input of `actions/checkout` takes them in non-cone
    /// mode. Empty means a full checkout. `checkout-set` reads it from the
    /// stored plan.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sparse: String,
    /// For each setup that the shard runs, the shard's tasks tagged
    /// `before:<setup>`, which must all end before the setup's main steps
    /// start. A setup left out starts at once, and so does a setup whose
    /// listed tasks all end in cache hits.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub holds: BTreeMap<CapName, BTreeSet<TaskKey>>,
    /// The shard's tasks in start order: the promoted ones, then the rest,
    /// each highest rank first.
    pub tasks: Vec<MatrixTask>,
    /// The plan's hash of each task that a shard task depends on but the shard
    /// does not run. Empty means that every dependency runs in the shard.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dependencies: BTreeMap<TaskKey, TaskHash>,
}

/// # Group Matrices
///
/// One matrix, which is a list of routed shards, for each job group.
pub type GroupMatrices = IndexMap<JobGroup, Vec<RoutedShard>>;

mod routed;

pub use routed::{PlanLocation, PlanStep, PlanStore, RoutedShard, ShardList};

#[cfg(test)]
mod matrix_tests;

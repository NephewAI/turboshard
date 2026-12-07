//! Matrix entries: what a workflow's shard job reads.

use std::collections::BTreeMap;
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
use crate::tasks::input::TaskKey;

/// A boolean in a matrix entry: whether a shard needs or has a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum CapFlag {
    /// False.
    Off,
    /// True.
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

/// One task of a shard: its id, planned seconds, hash and overlay environment.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixTask {
    /// The task's id, `package#task`.
    pub id: TaskKey,
    /// The planned seconds.
    #[serde_as(as = "DurationSeconds")]
    pub seconds: Duration,
    /// The plan's hash for the task, if it has one and the matrix is small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<TaskHash>,
    /// Overlay environment, for this task only.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
}

/// One shard, as a matrix job reads it.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixEntry {
    /// `linux 3/33 · trx`.
    pub name: ShardName,
    /// The job group.
    pub group: JobGroup,
    /// Position in the group, from 1.
    pub index: ShardIndex,
    /// The pool.
    pub pool: PoolName,
    /// The job's `runs-on`, rendered for this shard.
    #[serde(rename = "runs-on")]
    pub runs_on: RenderedRunsOn,
    /// Vcpus.
    pub cpus: CpuCount,
    /// Gigabytes of memory.
    pub ram: RunnerRam,
    /// Tasks at once.
    pub concurrency: TaskConcurrency,
    /// Test-runner workers per task.
    pub workers: TaskWorkers,
    /// The shard's planned seconds.
    #[serde_as(as = "DurationSeconds")]
    pub seconds: Duration,
    /// A flag per setup capability: whether the shard needs it.
    pub needs: BTreeMap<CapName, CapFlag>,
    /// The pool's capabilities: hosts, and setups it already provides.
    pub has: BTreeMap<CapName, CapFlag>,
    /// The config's run-wide `env`, rendered for this shard.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
    /// The shard's tasks, shortest first.
    pub tasks: Vec<MatrixTask>,
}

/// One matrix per job group.
pub type GroupMatrices = IndexMap<JobGroup, Vec<MatrixEntry>>;

impl MatrixEntry {
    /// The entry without the plan's hashes.
    #[must_use]
    pub fn without_hashes(&self) -> Self {
        let mut entry = self.clone();
        entry.tasks.iter_mut().for_each(|task| task.hash = None);
        entry
    }
}

#[cfg(test)]
mod tests;

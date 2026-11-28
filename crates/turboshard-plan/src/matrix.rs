//! Matrix entries: what a workflow's shard job reads.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::context::ShardIndex;
use crate::names::{
    CapName, EnvVar, JobGroup, PoolName, Rendered, ShardName, TaskHash,
};
use crate::pool::RenderedRunsOn;
use crate::profile::{Concurrency, Cpus, Ram, Workers};
use crate::task::TaskKey;
use crate::time::Seconds;

/// A boolean in a matrix entry: whether a shard needs or has a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Flag {
    /// False.
    Off,
    /// True.
    On,
}

impl From<bool> for Flag {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

impl From<Flag> for bool {
    fn from(flag: Flag) -> Self {
        flag == Flag::On
    }
}

/// One task of a shard: its planned seconds, hash and overlay environment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatrixTask {
    /// The planned seconds.
    pub seconds: Seconds,
    /// The plan's hash for the task, if it has one and the matrix is small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<TaskHash>,
    /// Overlay environment, for this task only.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
}

/// One shard, as a matrix job reads it.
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
    pub cpus: Cpus,
    /// Gigabytes of memory.
    pub ram: Ram,
    /// Tasks at once.
    pub concurrency: Concurrency,
    /// Test-runner workers per task.
    pub workers: Workers,
    /// The shard's planned seconds.
    pub seconds: Seconds,
    /// A flag per setup capability: whether the shard needs it.
    pub needs: BTreeMap<CapName, Flag>,
    /// The pool's host capabilities.
    pub has: BTreeMap<CapName, Flag>,
    /// The config's run-wide `env`, rendered for this shard.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<EnvVar, Rendered>,
    /// The shard's tasks, shortest first.
    pub tasks: IndexMap<TaskKey, MatrixTask>,
}

/// One matrix per job group.
pub type Matrices = IndexMap<JobGroup, Vec<MatrixEntry>>;

impl MatrixEntry {
    /// The entry without the plan's hashes.
    #[must_use]
    pub fn without_hashes(&self) -> Self {
        let mut entry = self.clone();
        for task in entry.tasks.values_mut() {
            task.hash = None;
        }
        entry
    }
}

#[cfg(test)]
mod tests;

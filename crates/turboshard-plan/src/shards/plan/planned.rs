//! The planned-task and shard-reference types of `plan.json`.

use std::fmt;
use std::time::Duration;

use serde::Serialize;
use serde_with::{DurationSeconds, SerializeDisplay, serde_as};

use crate::names::{CapName, HashReason, JobGroup, TaskHash};
use crate::request::cache::CacheState;
use crate::shards::context::ShardIndex;
use crate::shards::unit::UnitIndex;
use crate::tasks::input::TaskKey;
use crate::tasks::tag::TaskTag;
use crate::tasks::weight::TaskWeight;

/// # Shard Reference
///
/// A shard's place in `plan.json`, written as the job group and the index, such
/// as `linux/31`.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay)]
pub struct ShardRef {
    /// The job group of the shard.
    pub group: JobGroup,
    /// The position of the shard in its group, counting from 1.
    pub index: ShardIndex,
}

/// # Planned Task
///
/// A task that the plan runs, with its hash, cache state, weight, unit and
/// shard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedTask {
    /// The task's id.
    pub id: TaskKey,
    /// The hash that turbo computed for the task. `None` means that turbo has
    /// no hash yet.
    pub hash: Option<TaskHash>,
    /// The reason why turbo has no hash for the task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash_reason: Option<HashReason>,
    /// What the remote cache said about the task's hash.
    pub cache: CacheState,
    /// The tags of the task and of its package.
    pub tags: Vec<TaskTag>,
    /// The capabilities that the task needs.
    pub needs: Vec<CapName>,
    /// The weight that the plan gives the task, and where it came from.
    pub weight: TaskWeight,
    /// The unit that holds the task.
    pub unit: UnitIndex,
    /// The shard that runs the task.
    pub shard: ShardRef,
}

impl fmt::Display for ShardRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.group, self.index.0)
    }
}

/// # Traced Task
///
/// A task that a recorded trace vouches for. The run leaves it out when
/// `traces.skip` is `on`, and reports it as one it would leave out when it is
/// `shadow`.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TracedTask {
    /// The task's id.
    pub id: TaskKey,
    /// The time the plan gave the task, in whole seconds on the wire.
    #[serde_as(as = "DurationSeconds")]
    pub weight: Duration,
}

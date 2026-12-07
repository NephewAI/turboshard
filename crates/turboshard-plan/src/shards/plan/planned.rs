//! A planned task and its shard's place in plan.json.

use std::fmt;

use serde::Serialize;
use serde_with::SerializeDisplay;

use crate::names::{CapName, HashReason, JobGroup, TaskHash};
use crate::request::cache::CacheState;
use crate::shards::context::ShardIndex;
use crate::shards::unit::UnitIndex;
use crate::tasks::input::TaskKey;
use crate::tasks::tag::TaskTag;
use crate::tasks::weight::TaskWeight;

/// A shard's place in plan.json: `linux/31`.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay)]
pub struct ShardRef {
    /// The job group.
    pub group: JobGroup,
    /// The position in the group.
    pub index: ShardIndex,
}

/// A task that was planned, and where it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedTask {
    /// The task's id.
    pub id: TaskKey,
    /// Turbo's hash, when it has one.
    pub hash: Option<TaskHash>,
    /// Why turbo has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash_reason: Option<HashReason>,
    /// How it stood with the remote cache.
    pub cache: CacheState,
    /// Its tags and its package's.
    pub tags: Vec<TaskTag>,
    /// The capabilities it needs.
    pub needs: Vec<CapName>,
    /// What it is planned at.
    pub weight: TaskWeight,
    /// Its unit.
    pub unit: UnitIndex,
    /// Its shard.
    pub shard: ShardRef,
}

impl fmt::Display for ShardRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.group, self.index.0)
    }
}

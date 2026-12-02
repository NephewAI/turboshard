//! A planned task and its shard's place in plan.json.

use std::fmt;

use serde::Serialize;

use crate::cache::CacheState;
use crate::names::{CapName, HashReason, JobGroup, TaskHash};
use crate::shard_unit::UnitIndex;
use crate::task::TaskKey;
use crate::task_tag::TaskTag;
use crate::task_weight::TaskWeight;
use crate::template_context::ShardIndex;

/// A shard's place in plan.json: `linux/31`.
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl Serialize for ShardRef {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

//! The planner's task input, which `turbo/` fills from turbo's graph.

mod task_key;
mod task_list;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, HashReason, TaskHash};
use crate::task_tag::TaskTag;

pub use task_key::{TaskKey, TaskKeyError};
pub use task_list::{TaskList, TaskListError};

/// A task's position in the request's task map, which is sorted by id.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub struct TaskIndex(#[generator(0..8usize)] pub usize);

/// Whether turbo can cache a task.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum CachePolicy {
    /// The task's outputs go to the cache.
    Cached,
    /// `cache: false`: the task always runs.
    Uncached,
}

/// Whether the task has a script to run.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum ScriptPresence {
    /// A script: the task is planned.
    Present,
    /// No script: a group, looked through.
    Absent,
}

/// Whether `turbo.tasks` names the task directly.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum ListingStatus {
    /// Listed: planning starts here.
    Listed,
    /// Reached only as a dependency.
    Unlisted,
}

/// Whether the task is in the file-based affected scope.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum AffectedScope {
    /// Inputs changed since the base.
    Affected,
    /// Untouched.
    Unaffected,
}

/// A task of turbo's graph with what the planner reads; its id is its key.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct TurboTask {
    /// Turbo's hash; none when turbo defers it to run time.
    pub hash: Option<TaskHash>,
    /// Why turbo has no hash.
    pub hash_reason: Option<HashReason>,
    /// The dependencies, by position in the task list.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub deps: Vec<TaskIndex>,
    /// The task's own tags.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub tags: Vec<TaskTag>,
    /// The tags of the task's package.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub package_tags: Vec<TaskTag>,
    /// Whether turbo caches it.
    pub cacheable: CachePolicy,
    /// Whether it has a script.
    pub script: ScriptPresence,
    /// Whether `turbo.tasks` lists it.
    pub listing: ListingStatus,
    /// Whether it is in the affected scope.
    pub scope: AffectedScope,
    /// The variables it passes through: all an overlay may set.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub pass_through_env: Vec<EnvVar>,
}

impl TurboTask {
    /// Every tag that applies to the task: its own, then its package's.
    pub fn all_tags(&self) -> impl Iterator<Item = &TaskTag> {
        self.tags.iter().chain(&self.package_tags)
    }
}

#[cfg(test)]
mod tests;

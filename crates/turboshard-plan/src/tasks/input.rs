//! The planner's task input types, which the turbo crate fills from turbo's
//! task graph.

mod hash_parts;
mod task_key;
mod task_list;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, HashReason, TaskHash};
use crate::tasks::tag::TaskTag;

pub use hash_parts::TaskHashParts;
pub use task_key::TaskKey;
pub use task_list::TaskList;

/// # Task Index
///
/// The position of a task in the request's task list, which is sorted by task
/// id.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, TypeGenerator,
)]
pub struct TaskIndex(#[generator(0..8usize)] pub usize);

/// # Cache Policy
///
/// Whether turbo can cache a task, which comes from the task's `cache` setting
/// in `turbo.json`.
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
    /// The task has `cache: false`, so it always runs.
    Uncached,
}

/// # Script Presence
///
/// Whether a task has a script to run.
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
    /// The task has a script, so the planner plans it.
    Present,
    /// The task has no script, so it is a group that the planner looks through.
    Absent,
}

/// # Listing Status
///
/// Whether the `tasks` of `turbo.json` name the task directly.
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
    /// The task is listed, so planning starts there.
    Listed,
    /// The task is reached only as a dependency.
    Unlisted,
}

/// # Affected Scope
///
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
    /// The task's inputs changed since the base.
    Affected,
    /// The task's inputs did not change.
    Unaffected,
}

/// # Turbo Task
///
/// A task of turbo's graph with the fields that the planner reads. Its id is
/// its key in the task list.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct TurboTask {
    /// The hash that turbo computed for the task. `None` means that turbo
    /// defers the hash to run time.
    pub hash: Option<TaskHash>,
    /// The reason why turbo has no hash for the task.
    pub hash_reason: Option<HashReason>,
    /// The task's dependencies, as positions in the task list.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub deps: Vec<TaskIndex>,
    /// The task's own tags.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub tags: Vec<TaskTag>,
    /// The tags of the task's package.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub package_tags: Vec<TaskTag>,
    /// Whether turbo caches the task.
    pub cacheable: CachePolicy,
    /// Whether the task has a script.
    pub script: ScriptPresence,
    /// Whether `turbo.json` lists the task.
    pub listing: ListingStatus,
    /// Whether the task is in the affected scope.
    pub scope: AffectedScope,
    /// The variables that the task passes through, which are the only ones an
    /// overlay may set.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub pass_through_env: Vec<EnvVar>,
    /// The globs of the files the task writes, from its package's directory
    /// or from `$TURBO_ROOT$`.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub outputs: Vec<String>,
    /// The components of the task's hash, which a shard compares with its own
    /// to explain a hash mismatch. `None` means that turbo has no hash for the
    /// task.
    pub parts: Option<TaskHashParts>,
}

impl TurboTask {
    /// # Task Tags
    ///
    /// Returns every tag that applies to the task: its own first, then its
    /// package's.
    pub fn all_tags(&self) -> impl Iterator<Item = &TaskTag> {
        self.tags.iter().chain(&self.package_tags)
    }
}

#[cfg(test)]
mod input_tests;

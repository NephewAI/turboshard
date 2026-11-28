//! The planner's task input, which `turbo/` fills from turbo's graph.

mod key;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{EnvVar, HashReason, TaskHash};
use crate::tag::Tag;

pub use key::{TaskKey, TaskKeyError};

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
pub enum Cacheable {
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
pub enum Script {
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
pub enum Listing {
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
pub enum Scope {
    /// Inputs changed since the base.
    Affected,
    /// Untouched.
    Unaffected,
}

/// A task of turbo's graph with what the planner reads; its id is its key.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Task {
    /// Turbo's hash; none when turbo defers it to run time.
    pub hash: Option<TaskHash>,
    /// Why turbo has no hash.
    pub hash_reason: Option<HashReason>,
    /// The dependencies, by id; each must be a task of the graph.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub deps: Vec<TaskKey>,
    /// The task's own tags.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub tags: Vec<Tag>,
    /// The tags of the task's package.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub package_tags: Vec<Tag>,
    /// Whether turbo caches it.
    pub cacheable: Cacheable,
    /// Whether it has a script.
    pub script: Script,
    /// Whether `turbo.tasks` lists it.
    pub listing: Listing,
    /// Whether it is in the affected scope.
    pub scope: Scope,
    /// The variables it passes through: all an overlay may set.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub pass_through_env: Vec<EnvVar>,
}

impl Task {
    /// Every tag that applies to the task: its own, then its package's.
    pub fn all_tags(&self) -> impl Iterator<Item = &Tag> {
        self.tags.iter().chain(&self.package_tags)
    }
}

#[cfg(test)]
mod tests;

//! The planner's task input, which `turbo/` fills from turbo's graph.

use std::fmt;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turborepo_task_id::TaskId;

use crate::names::{
    EnvVar, HashReason, InputText, PackageName, TaskHash, TaskName,
};
use crate::tag::Tag;

/// A task's identity: its package and its name, as `package#task`.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskKey;
///
/// let key: TaskKey = "@nephew/app#test:web".parse().unwrap();
/// assert_eq!(key.package.0, "@nephew/app");
/// assert_eq!(key.to_task_id().to_string(), "@nephew/app#test:web");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct TaskKey {
    /// The workspace package, `//` for the root.
    pub package: PackageName,
    /// The task's name in that package.
    pub task: TaskName,
}

/// A task id with no `#` between its package and its name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "task id `{0}` has no `package#task` shape; write the package, then `#`, then the task"
)]
pub struct TaskKeyError(pub InputText);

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

/// One task of turbo.s graph, with what the planner reads of it; its id is its key in the request.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Task {
    /// Turbo's hash; none when turbo defers it to run time.
    pub hash: Option<TaskHash>,
    /// Why turbo has no hash.
    pub hash_reason: Option<HashReason>,
    /// The dependencies, by id; ids the graph lacks are ignored.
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

impl TaskKey {
    /// The same id as turbo's type.
    #[must_use]
    pub fn to_task_id(&self) -> TaskId<'static> {
        TaskId::from_static(self.package.0.clone(), self.task.0.clone())
    }
}

impl From<&TaskId<'_>> for TaskKey {
    fn from(id: &TaskId<'_>) -> Self {
        Self {
            package: PackageName::from(id.package()),
            task: TaskName::from(id.task()),
        }
    }
}

impl FromStr for TaskKey {
    type Err = TaskKeyError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.split_once('#') {
            Some((package, task)) if !package.is_empty() => Ok(Self {
                package: package.into(),
                task: task.into(),
            }),
            _ => Err(TaskKeyError(InputText::from(raw))),
        }
    }
}

impl TryFrom<String> for TaskKey {
    type Error = TaskKeyError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        raw.parse()
    }
}

impl fmt::Display for TaskKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.package, self.task)
    }
}

impl From<TaskKey> for String {
    fn from(key: TaskKey) -> Self {
        key.to_string()
    }
}

impl Task {
    /// Every tag that applies to the task: its own, then its package's.
    pub fn all_tags(&self) -> impl Iterator<Item = &Tag> {
        self.tags.iter().chain(&self.package_tags)
    }
}

#[cfg(test)]
mod tests;

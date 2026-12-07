//! The matcher the weight rules and the tag rules share.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{PackageName, TaskName};
use crate::tasks::input::TaskKey;
use crate::tasks::tag::TaskTag;

/// What a rule matches on: one of `id`, `task`, `package` and `tag`.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum RuleMatcher {
    /// One task, by its full id.
    Id(TaskKey),
    /// Every task of this name.
    Task(TaskName),
    /// Every task of this package.
    Package(PackageName),
    /// Every task carrying this tag, its own or its package's.
    Tag(TaskTag),
}

impl RuleMatcher {
    /// Whether the matcher picks the task with this id and these tags.
    pub fn matches_tags<'a>(
        &self,
        id: &TaskKey,
        mut tags: impl Iterator<Item = &'a TaskTag>,
    ) -> bool {
        match self {
            Self::Id(own) => own == id,
            Self::Task(name) => *name == id.task,
            Self::Package(package) => *package == id.package,
            Self::Tag(tag) => tags.any(|own| own == tag),
        }
    }
}

#[cfg(test)]
mod tests;

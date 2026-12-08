//! The [`RuleMatcher`] type that the weight rules and the tag rules use to pick
//! tasks.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{PackageName, TaskName};
use crate::tasks::input::TaskKey;
use crate::tasks::tag::TaskTag;

/// # Task Rule Matcher
///
/// Picks tasks for a config rule. A rule sets exactly one of the `id`, `task`,
/// `package` or `tag` keys, and the key decides which tasks match.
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
    /// Matches one task by its full `package#task` id.
    Id(TaskKey),
    /// Matches every task with this name, in any package.
    Task(TaskName),
    /// Matches every task in this package.
    Package(PackageName),
    /// Matches every task that carries this tag, either on the task itself or
    /// on its package.
    Tag(TaskTag),
}

impl RuleMatcher {
    /// # Matcher Test
    ///
    /// Returns whether the matcher picks the task with this id and these tags.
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
mod matcher_tests;

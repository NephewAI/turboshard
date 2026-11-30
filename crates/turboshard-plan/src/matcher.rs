//! The matcher the weight rules and the tag rules share.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::Serialize;

use crate::names::{PackageName, TaskName};
use crate::tag::TaskTag;
use crate::task::TaskKey;

/// What a rule matches on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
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

/// A rule with no matcher, or with several.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a rule needs exactly one of id, task, package and tag, found {found}")]
pub struct RuleError {
    /// How many of the four were written.
    pub found: MatcherCount,
}

/// How many matchers a rule was written with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatcherCount(pub u8);

impl std::fmt::Display for MatcherCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl RuleMatcher {
    /// The matcher a rule wrote, when it wrote exactly one.
    pub fn from_written(
        id: Option<TaskKey>,
        task: Option<TaskName>,
        package: Option<PackageName>,
        tag: Option<TaskTag>,
    ) -> Result<Self, RuleError> {
        let matchers = [
            id.map(Self::Id),
            task.map(Self::Task),
            package.map(Self::Package),
            tag.map(Self::Tag),
        ];
        let mut written = matchers.into_iter().flatten();
        match (written.next(), written.next()) {
            (Some(matcher), None) => Ok(matcher),
            (first, second) => {
                let seen = u8::from(first.is_some())
                    .saturating_add(u8::from(second.is_some()));
                let more = u8::try_from(written.count()).unwrap_or(u8::MAX);
                Err(RuleError {
                    found: MatcherCount(seen.saturating_add(more)),
                })
            }
        }
    }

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

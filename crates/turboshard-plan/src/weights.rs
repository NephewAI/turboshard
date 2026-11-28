//! Task weights: what a task is planned at when the cache has no duration.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::names::{PackageName, TaskName};
use crate::tag::TaskTag;
use crate::task::{TaskKey, TurboTask};
use crate::time::DurationSeconds;

/// What a fallback rule matches on.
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

/// A weight for the tasks a matcher picks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub struct FallbackRule {
    /// Which tasks the rule weighs.
    #[serde(flatten)]
    pub matcher: RuleMatcher,
    /// Their planned seconds.
    pub seconds: DurationSeconds,
}

/// A fallback rule as written: every matcher optional, to be checked.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawFallbackRule {
    /// The `id` matcher.
    id: Option<TaskKey>,
    /// The `task` matcher.
    task: Option<TaskName>,
    /// The `package` matcher.
    package: Option<PackageName>,
    /// The `tag` matcher.
    tag: Option<TaskTag>,
    /// The rule's weight.
    seconds: DurationSeconds,
}

/// A fallback rule with no matcher, or with several.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "a fallback rule needs exactly one of id, task, package and tag, \
     found {found}"
)]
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

impl TryFrom<RawFallbackRule> for FallbackRule {
    type Error = RuleError;

    fn try_from(raw: RawFallbackRule) -> Result<Self, Self::Error> {
        let matchers = [
            raw.id.map(RuleMatcher::Id),
            raw.task.map(RuleMatcher::Task),
            raw.package.map(RuleMatcher::Package),
            raw.tag.map(RuleMatcher::Tag),
        ];
        let mut written = matchers.into_iter().flatten();
        match (written.next(), written.next()) {
            (Some(matcher), None) => Ok(Self {
                matcher,
                seconds: raw.seconds,
            }),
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
}

impl<'de> Deserialize<'de> for FallbackRule {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawFallbackRule::deserialize(de)?;
        Self::try_from(raw).map_err(serde::de::Error::custom)
    }
}

impl FallbackRule {
    /// Whether the rule weighs this task.
    #[must_use]
    pub fn matches_task(&self, id: &TaskKey, task: &TurboTask) -> bool {
        match &self.matcher {
            RuleMatcher::Id(own) => own == id,
            RuleMatcher::Task(name) => *name == id.task,
            RuleMatcher::Package(package) => *package == id.package,
            RuleMatcher::Tag(tag) => task.all_tags().any(|own| own == tag),
        }
    }
}

/// Weights for tasks the remote cache has no duration for.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{DurationSeconds, WeightRules};
///
/// let weights: WeightRules = serde_json::from_str(
///     r#"{"fallback": [{"task": "test", "seconds": 60}]}"#,
/// ).unwrap();
/// assert_eq!(weights.default_seconds, DurationSeconds(10));
/// assert!(serde_json::from_str::<WeightRules>(
///     r#"{"fallback": [{"task": "test", "package": "//", "seconds": 1}]}"#,
/// ).is_err());
/// ```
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
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct WeightRules {
    /// Rules in order; the first match wins.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub fallback: Vec<FallbackRule>,
    /// Seconds for a task no rule matches.
    pub default_seconds: DurationSeconds,
}

impl Default for WeightRules {
    fn default() -> Self {
        Self {
            fallback: Vec::new(),
            default_seconds: DurationSeconds(10),
        }
    }
}

#[cfg(test)]
mod tests;

//! Task weights: what a task is planned at when the cache has no duration.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::{DurationSeconds, serde_as};

use crate::names::{PackageName, TaskName};
use crate::rule_matcher::{RuleError, RuleMatcher};
use crate::task::{TaskKey, TurboTask};
use crate::task_tag::TaskTag;

/// A weight for the tasks a matcher picks.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
#[schemars(with = "RawFallbackRule")]
pub struct FallbackRule {
    /// Which tasks the rule weighs.
    #[serde(flatten)]
    pub matcher: RuleMatcher,
    /// Their planned seconds.
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..3_600u64).map_gen(Duration::from_secs))]
    pub seconds: Duration,
}

/// A weight for the tasks one of `id`, `task`, `package` and `tag` picks.
#[serde_as]
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawFallbackRule {
    /// One task, by its full id.
    id: Option<TaskKey>,
    /// Every task of this name.
    task: Option<TaskName>,
    /// Every task of this package.
    package: Option<PackageName>,
    /// Every task carrying this tag, its own or its package's.
    tag: Option<TaskTag>,
    /// The rule's weight.
    #[serde_as(as = "DurationSeconds")]
    seconds: Duration,
}

impl TryFrom<RawFallbackRule> for FallbackRule {
    type Error = RuleError;

    fn try_from(raw: RawFallbackRule) -> Result<Self, Self::Error> {
        RuleMatcher::from_written(raw.id, raw.task, raw.package, raw.tag).map(
            |matcher| Self {
                matcher,
                seconds: raw.seconds,
            },
        )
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
        self.matcher.matches_tags(id, task.all_tags())
    }
}

/// Weights for tasks the remote cache has no duration for.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use turboshard_plan::WeightRules;
///
/// let weights: WeightRules = serde_json::from_str(
///     r#"{"fallback": [{"task": "test", "seconds": 60}]}"#,
/// ).unwrap();
/// assert_eq!(weights.default_seconds, Duration::from_secs(10));
/// assert!(serde_json::from_str::<WeightRules>(
///     r#"{"fallback": [{"task": "test", "package": "//", "seconds": 1}]}"#,
/// ).is_err());
/// ```
#[serde_as]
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
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..3_600u64).map_gen(Duration::from_secs))]
    pub default_seconds: Duration,
}

impl Default for WeightRules {
    fn default() -> Self {
        Self {
            fallback: Vec::new(),
            default_seconds: Duration::from_secs(10),
        }
    }
}

#[cfg(test)]
mod tests;

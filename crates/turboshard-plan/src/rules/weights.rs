//! The config's `weights` section: what a task is planned at when the cache has
//! no duration.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};

use crate::no_strays::NoStrays;
use crate::rules::matcher::RuleMatcher;
use crate::tasks::input::{TaskKey, TurboTask};

/// # Fallback Weight Rule
///
/// Gives a fixed weight to the tasks that its matcher picks, when the cache has
/// no duration.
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
#[serde(rename_all = "kebab-case")]
pub struct FallbackRule {
    /// The tasks that the rule weighs.
    #[serde(flatten)]
    pub matcher: RuleMatcher,
    /// The planned time of each matched task, in whole seconds.
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..3_600u64).map_gen(Duration::from_secs))]
    pub seconds: Duration,
    /// Rejects any other key, so a typo in the config is an error.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

impl FallbackRule {
    /// # Fallback Rule Match
    ///
    /// Returns whether the rule weighs this task.
    #[must_use]
    pub fn matches_task(&self, id: &TaskKey, task: &TurboTask) -> bool {
        self.matcher.matches_tags(id, task.all_tags())
    }
}

/// # Weight Rules
///
/// The weights for tasks that the remote cache has no duration for. The first
/// matching fallback rule decides a task's weight, and the default applies when
/// none matches.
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
    /// The fallback rules, in order. The first rule that matches a task wins.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub fallback: Vec<FallbackRule>,
    /// The planned time, in whole seconds, of a task that no fallback rule
    /// matches.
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
mod weights_tests;

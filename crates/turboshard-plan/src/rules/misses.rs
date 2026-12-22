//! The config's `miss-limit` section: how many cache misses one run may plan.

use std::fmt;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::DeserializeFromStr;

use crate::names::{InputText, TaskName};
use crate::tasks::input::TaskKey;

/// # Missed Task Count
///
/// A number of tasks that missed the remote cache.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct MissCount(u32);

impl fmt::Display for MissCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// # Miss Limit Override
///
/// The `miss-limit` input of one run: a whole number that replaces the
/// config's `most`, or `off`, which lifts the limit.
///
/// # Examples
///
/// ```
/// use turboshard_plan::MissCap;
///
/// assert_eq!("off".parse::<MissCap>().unwrap(), MissCap::Off);
/// assert!(matches!("50".parse().unwrap(), MissCap::Most(_)));
/// assert_eq!("5O".parse::<MissCap>().unwrap_err().to_string(),
///     "a miss limit is a whole number or off, got `5O`");
/// ```
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, TypeGenerator, DeserializeFromStr,
)]
pub enum MissCap {
    /// The run has no limit.
    Off,
    /// The run may plan this many missed tasks.
    Most(MissCount),
}

/// # Invalid Miss Limit Error
///
/// The error for a miss limit that is neither a whole number nor `off`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a miss limit is a whole number or off, got `{0}`")]
pub struct MissCapError(pub InputText);

impl FromStr for MissCap {
    type Err = MissCapError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let number = || text.parse().ok().map(MissCount).map(Self::Most);
        (text == "off")
            .then_some(Self::Off)
            .or_else(number)
            .ok_or_else(|| MissCapError(InputText::from(text)))
    }
}

/// # Miss Limit
///
/// The config's `miss-limit` section. A plan with more missed tasks than
/// `most` fails before any shard starts.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{MissLimit, TaskKey};
///
/// let limit: MissLimit = serde_json::from_str(
///     r#"{"most": 1, "except": ["check:migration-fork"]}"#,
/// )
/// .unwrap();
/// let app: TaskKey = "app#test".parse().unwrap();
/// let web: TaskKey = "web#test".parse().unwrap();
/// let fork: TaskKey = "db#check:migration-fork".parse().unwrap();
/// assert!(limit.check_missed([&app, &fork]).is_ok());
/// assert_eq!(limit.check_missed([&app, &web]).unwrap_err().to_string(),
///     "2 tasks missed the cache, over the miss limit of 1");
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct MissLimit {
    /// The most missed tasks that a run may plan.
    pub most: MissCount,
    /// The names of the tasks that never count, such as one that only CI can
    /// run.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub except: Vec<TaskName>,
    /// What the failure tells people to do; `None` adds nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[generator(produce::<bool>().map_gen(|on| on.then(|| "fill it".into())))]
    pub hint: Option<String>,
}

/// # Miss Limit Error
///
/// The error for a plan with more missed tasks than its limit.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "{} tasks missed the cache, over the miss limit of {most}{}",
    .missed.len(),
    .hint.as_ref().map_or_else(String::new, |hint| format!(": {hint}"))
)]
pub struct MissLimitError {
    /// The missed tasks that count, in the order of the plan.
    pub missed: Vec<TaskKey>,
    /// The limit that they pass.
    pub most: MissCount,
    /// What the config tells people to do; `None` when it says nothing.
    pub hint: Option<String>,
}

impl MissLimit {
    /// # Pick Run Limit
    ///
    /// Returns the limit of one run: the config's section, with `most` replaced
    /// by the run's own number. `None` means that the run has no limit.
    #[must_use]
    pub fn pick_for_run(
        configured: Option<&Self>,
        run: Option<MissCap>,
    ) -> Option<Self> {
        match run {
            None => configured.cloned(),
            Some(MissCap::Off) => None,
            Some(MissCap::Most(most)) => Some(Self {
                most,
                ..configured.cloned().unwrap_or_default()
            }),
        }
    }

    /// # Check Missed Tasks
    ///
    /// Fails with the tasks that count when there are more of them than `most`.
    pub fn check_missed<'a>(
        &self,
        missed: impl IntoIterator<Item = &'a TaskKey>,
    ) -> Result<(), MissLimitError> {
        let counted = missed
            .into_iter()
            .filter(|key| !self.except.contains(&key.task));
        let missed: Vec<TaskKey> = counted.cloned().collect();
        let within = u32::try_from(missed.len())
            .is_ok_and(|count| MissCount(count) <= self.most);
        within.then_some(()).ok_or_else(|| MissLimitError {
            missed,
            most: self.most,
            hint: self.hint.clone(),
        })
    }
}

#[cfg(test)]
mod misses_tests;

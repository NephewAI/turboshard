//! The config's `traces` section: whether a run records the files its tasks
//! read, and which tasks it records.

use std::num::{NonZeroU16, NonZeroU64};

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::names::{InputText, TaskName};
use crate::shards::context::RunId;

/// # Trace Sampling Rate
///
/// How often a run records traces, written `1/N`: one workflow run in `N`
/// records, chosen from the run id alone so that every shard of a run agrees.
/// `N` is a whole number from 1 to 65535.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{RunId, SampleRate};
///
/// let rate: SampleRate = "1/20".parse().unwrap();
/// assert_eq!(rate.to_string(), "1/20");
/// assert!("1/1".parse::<SampleRate>().unwrap().selects(RunId(42)));
/// assert!("2/20".parse::<SampleRate>().is_err());
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    JsonSchema,
    TypeGenerator,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[schemars(with = "String")]
pub struct SampleRate(
    #[generator(
        produce::<u16>()
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n.saturating_sub(1)))
    )]
    NonZeroU16,
);

/// # Invalid Sampling Rate Error
///
/// The error for a sampling rate that is not `1/N` with `N` from 1 to 65535.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a sampling rate is written 1/N with N from 1 to 65535, got `{0}`")]
pub struct SampleRateError(pub InputText);

impl SampleRate {
    /// Whether the run with `run` is one of the sampled runs.
    #[must_use]
    pub fn selects(self, run: RunId) -> bool {
        let mut mixed = run.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        mixed % NonZeroU64::from(self.0) == 0
    }
}

impl std::str::FromStr for SampleRate {
    type Err = SampleRateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.strip_prefix("1/")
            .filter(|window| window.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|window| window.parse::<NonZeroU16>().ok())
            .map(Self)
            .ok_or_else(|| SampleRateError(text.to_owned().into()))
    }
}

impl std::fmt::Display for SampleRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "1/{}", self.0)
    }
}

/// # Trace Skip Mode
///
/// What a run does with the recorded traces of tasks that missed turbo's cache.
/// It is the `skip` key of the config's `traces` section.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum TraceSkip {
    /// Reads no traces.
    #[default]
    Off,
    /// Matches traces and reports the tasks it would skip, but runs them.
    Shadow,
    /// Leaves out the tasks whose trace matches.
    On,
}

impl TraceSkip {
    /// Whether the mode reads traces at all.
    #[must_use]
    pub const fn is_reading(self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// # Traces Config
///
/// The config's `traces` section. A sampled run records, on each shard, every
/// file a task's process tree reads, and stores the trace of each task that ran
/// and passed. Left out, nothing records.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{RunId, TaskName, TracesConfig};
///
/// let traces: TracesConfig =
///     serde_json::from_str(r#"{"record": "1/1", "tasks": ["test"]}"#)
///         .unwrap();
/// assert!(traces.is_recording(RunId(7)));
/// assert!(traces.covers(&TaskName::from("test")));
/// assert!(!traces.covers(&TaskName::from("lint")));
/// assert!(!TracesConfig::default().is_recording(RunId(7)));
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
pub struct TracesConfig {
    /// The share of runs that record, `1/N`; `None` means no run records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<SampleRate>,
    /// The names of the tasks to trace; empty means every task.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub tasks: Vec<TaskName>,
    /// What the plan does with recorded traces; defaults to `off`.
    #[serde(default, skip_serializing_if = "is_skip_off")]
    pub skip: TraceSkip,
}

/// Whether the mode is the default, so serialisation leaves it out.
fn is_skip_off(skip: &TraceSkip) -> bool {
    *skip == TraceSkip::Off
}

impl TracesConfig {
    /// Whether the run with `run` records.
    #[must_use]
    pub fn is_recording(&self, run: RunId) -> bool {
        self.record.is_some_and(|rate| rate.selects(run))
    }

    /// Whether a recording run traces the tasks named `task`.
    #[must_use]
    pub fn covers(&self, task: &TaskName) -> bool {
        self.tasks.is_empty() || self.tasks.contains(task)
    }
}

#[cfg(test)]
mod traces_tests;

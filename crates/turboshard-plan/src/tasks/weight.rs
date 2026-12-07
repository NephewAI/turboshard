//! The [`TaskWeight`] type: a task's planned time and where that time came
//! from.

use std::fmt;
use std::time::Duration;

use bolero_generator::TypeGenerator;
use serde::{Serialize, Serializer};
use serde_with::{DurationSeconds, serde_as};

use crate::duration::round_up_seconds;
use crate::names::{TaskHash, TaskName};
use crate::shards::context::RunId;

/// # Fallback Rule Index
///
/// The position of a fallback rule in the config's `weights` rules.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RuleIndex(pub u16);

/// # Weight Source
///
/// Where a task's weight came from. It is written in `plan.json` under the
/// `source` key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TypeGenerator)]
#[serde(tag = "source", rename_all = "kebab-case")]
pub enum WeightSource {
    /// The remote cache's duration for an older hash of the task.
    Cache {
        /// The older hash that the duration is for.
        hash: TaskHash,
        /// The run that recorded the duration.
        run: RunId,
    },
    /// The mean of the recorded durations of the tasks with this name.
    NameMean {
        /// The task name that the mean is for.
        task: TaskName,
    },
    /// A fallback rule from the config.
    Fallback {
        /// The first rule that matched the task.
        rule: RuleIndex,
    },
    /// The `default-seconds` value, which applies when nothing else does.
    Default,
}

/// # Task Weight
///
/// The time that a task is planned at, together with the source of that time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskWeight {
    /// The planned duration.
    pub duration: Duration,
    /// Where the duration came from.
    pub source: WeightSource,
}

/// A weight as `plan.json` writes it: whole seconds, then the source.
#[serde_as]
#[derive(Serialize)]
struct WeightJson<'a> {
    /// The planned time, in whole seconds.
    #[serde_as(as = "DurationSeconds")]
    seconds: Duration,
    /// Where the time came from.
    #[serde(flatten)]
    source: &'a WeightSource,
}

impl Serialize for TaskWeight {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        WeightJson {
            seconds: round_up_seconds(self.duration),
            source: &self.source,
        }
        .serialize(serializer)
    }
}

impl fmt::Display for WeightSource {
    /// Writes where the weight came from, in words.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cache { hash, run } => {
                write!(
                    f,
                    "the remote cache's duration for {hash} in run {}",
                    run.0
                )
            }
            Self::NameMean { task } => {
                write!(f, "the mean for tasks named {task}")
            }
            Self::Fallback { rule } => write!(f, "fallback rule {}", rule.0),
            Self::Default => f.write_str("default-seconds"),
        }
    }
}

impl fmt::Display for TaskWeight {
    /// Writes the planned milliseconds and where they came from, in words.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ms, from {}", self.duration.as_millis(), self.source)
    }
}

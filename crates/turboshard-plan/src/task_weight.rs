//! A task's weight and where it came from.

use bolero_generator::TypeGenerator;
use serde::{Serialize, Serializer};

use crate::duration::{DurationMillis, DurationSeconds};
use crate::names::{TaskHash, TaskName};
use crate::template_context::RunId;

/// The position of a fallback rule in the config.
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

/// Where a task's weight came from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TypeGenerator)]
#[serde(tag = "source", rename_all = "kebab-case")]
pub enum WeightSource {
    /// The remote cache's duration for an older hash of the task.
    Cache {
        /// The hash the duration is for.
        hash: TaskHash,
        /// The run that recorded it.
        run: RunId,
    },
    /// The mean of the recorded durations of tasks with this name.
    NameMean {
        /// The task name.
        task: TaskName,
    },
    /// A fallback rule.
    Fallback {
        /// The first matching rule.
        rule: RuleIndex,
    },
    /// `default-seconds`.
    Default,
}

/// What a task is planned at, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskWeight {
    /// The planned duration.
    pub duration: DurationMillis,
    /// Where it came from.
    pub source: WeightSource,
}

/// A weight as plan.json writes it: whole seconds, then the source.
#[derive(Serialize)]
struct WeightJson<'a> {
    /// The planned seconds.
    seconds: DurationSeconds,
    /// Where they came from.
    #[serde(flatten)]
    source: &'a WeightSource,
}

impl Serialize for TaskWeight {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let seconds = DurationSeconds::from(self.duration);
        WeightJson {
            seconds,
            source: &self.source,
        }
        .serialize(serializer)
    }
}

impl WeightSource {
    /// Where the weight came from, in words.
    pub(crate) fn describe_source(&self) -> String {
        match self {
            Self::Cache { hash, run } => {
                format!(
                    "the remote cache's duration for {hash} in run {}",
                    run.0
                )
            }
            Self::NameMean { task } => {
                format!("the mean for tasks named {task}")
            }
            Self::Fallback { rule } => format!("fallback rule {}", rule.0),
            Self::Default => "default-seconds".to_owned(),
        }
    }
}

impl TaskWeight {
    /// The planned milliseconds and where they came from, in words.
    pub(crate) fn describe_weight(&self) -> String {
        format!(
            "{} ms, from {}",
            self.duration.0,
            self.source.describe_source()
        )
    }
}

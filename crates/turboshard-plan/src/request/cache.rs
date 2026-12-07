//! Cache answers and recorded durations, which the binary looks up.

use std::collections::BTreeMap;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use serde::{Deserialize, Serialize};
use serde_with::{DurationMilliSeconds, serde_as};

use crate::names::TaskHash;
use crate::shards::context::RunId;
use crate::tasks::input::TaskKey;

/// What the remote cache said about a hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub enum CacheState {
    /// The artifact exists.
    Hit,
    /// It doesn't.
    Miss,
    /// The cache couldn't say.
    Unknown,
}

/// A duration the remote cache recorded for an older hash of a task.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TypeGenerator)]
pub struct RecordedDuration {
    /// How long the task took.
    #[serde_as(as = "DurationMilliSeconds")]
    #[generator((0..600_000u64).map_gen(Duration::from_millis))]
    pub duration: Duration,
    /// The hash the duration is for.
    pub hash: TaskHash,
    /// The run that produced it.
    pub run: RunId,
}

/// The other run's plan, for `defer-to`: the tasks it runs, by id and hash.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct OtherPlan {
    /// Each task the other plan runs, with its hash.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub runs: BTreeMap<TaskKey, TaskHash>,
}

/// Whether the run is forced past the cache.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "bool")]
#[derive(TypeGenerator)]
pub enum CacheForce {
    /// Trust the cache.
    #[default]
    Off,
    /// Plan and run everything; shards pass `--force`.
    On,
}

/// A set flag forces the run; a clear one trusts the cache.
///
/// # Examples
///
/// ```
/// use turboshard_plan::CacheForce;
/// assert_eq!(CacheForce::from(true), CacheForce::On);
/// assert_eq!(CacheForce::from(false), CacheForce::Off);
/// ```
impl From<bool> for CacheForce {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[cfg(test)]
mod tests;

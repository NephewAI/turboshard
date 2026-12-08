//! Types for the remote cache's answers, recorded durations, the deferred plan
//! and cache forcing.

use std::collections::BTreeMap;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use serde::{Deserialize, Serialize};
use serde_with::{DurationMilliSeconds, serde_as};

use crate::names::TaskHash;
use crate::shards::context::RunId;
use crate::tasks::input::TaskKey;

/// # Remote Cache Answer
///
/// What turbo's remote cache reports for a task hash. Only a `Hit` lets the
/// planner skip a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub enum CacheState {
    /// The cached artifact exists, so the task need not run.
    Hit,
    /// The cached artifact does not exist, so the task must run.
    Miss,
    /// The cache could not answer, for example because it was unreachable.
    Unknown,
}

/// # Recorded Task Duration
///
/// A duration that the remote cache recorded for an older hash of a task. The
/// planner uses it as the task's weight when turbo has no duration for the
/// current hash.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TypeGenerator)]
pub struct RecordedDuration {
    /// How long the task took, in milliseconds on the wire.
    #[serde_as(as = "DurationMilliSeconds")]
    #[generator((0..600_000u64).map_gen(Duration::from_millis))]
    pub duration: Duration,
    /// The older task hash that the duration belongs to.
    pub hash: TaskHash,
    /// The run that recorded the duration.
    pub run: RunId,
}

/// # Deferred Run Plan
///
/// The plan of another run, which a `defer-to` rule consults. It lists the
/// tasks that run executes, each with its hash, so this run can leave the same
/// tasks to it.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct OtherPlan {
    /// Each task the other run executes, keyed by task, with the hash it runs
    /// under.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub runs: BTreeMap<TaskKey, TaskHash>,
}

/// # Cache Force Mode
///
/// Whether the run bypasses the remote cache. It deserializes from the `force`
/// boolean input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "bool")]
#[derive(TypeGenerator)]
pub enum CacheForce {
    /// Trust the remote cache and skip tasks that hit.
    #[default]
    Off,
    /// Plan and run every task, and pass `--force` to turbo in each shard.
    On,
}

/// Converts the `force` input: `true` forces the run, `false` trusts the cache.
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
mod cache_tests;

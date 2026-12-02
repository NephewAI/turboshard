//! Cache answers and recorded durations, which the binary looks up.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use serde::Serialize;

use crate::duration::DurationMillis;
use crate::names::TaskHash;
use crate::task::TaskKey;
use crate::template_context::RunId;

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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TypeGenerator)]
pub struct RecordedDuration {
    /// How long the task took.
    pub duration: DurationMillis,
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, TypeGenerator)]
pub enum CacheForce {
    /// Trust the cache.
    #[default]
    Off,
    /// Plan and run everything; shards pass `--force`.
    On,
}

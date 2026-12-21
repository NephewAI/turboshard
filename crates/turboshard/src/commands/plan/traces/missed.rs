//! The tasks that missed turbo's cache and could be skipped by a trace.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    CachePolicy, CacheState, ScriptPresence, TaskHash, TaskKey, TurboTask,
};
use turboshard_turbo::{LoadedGraph, MissKind, TraceFindings, TraceMiss};

/// The tasks that run a script, are cacheable and missed turbo's cache.
pub(super) struct MissedTasks(pub(super) BTreeSet<TaskKey>);

impl MissedTasks {
    /// Lists the graph's tasks whose hash the cache does not hold.
    pub(super) fn list_missed(
        graph: &LoadedGraph,
        cache: &BTreeMap<TaskHash, CacheState>,
    ) -> Self {
        let held = |task: &TurboTask| {
            task.hash.as_ref().and_then(|hash| cache.get(hash))
                == Some(&CacheState::Hit)
        };
        Self(
            graph
                .graph
                .tasks
                .iter()
                .filter(|(_, task)| {
                    task.script == ScriptPresence::Present
                        && task.cacheable == CachePolicy::Cached
                        && !held(task)
                })
                .map(|(key, _)| key.clone())
                .collect(),
        )
    }

    /// Gives the findings of a plan that could not read the checkout: every
    /// missed task has no candidate.
    pub(super) fn find_nothing(&self) -> TraceFindings {
        TraceFindings {
            missed: self
                .0
                .iter()
                .map(|key| {
                    (
                        key.clone(),
                        TraceMiss::without_detail(MissKind::NoCandidate),
                    )
                })
                .collect(),
            ..TraceFindings::default()
        }
    }
}

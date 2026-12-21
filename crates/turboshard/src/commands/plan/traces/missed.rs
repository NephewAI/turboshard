//! The tasks that missed turbo's cache and could be skipped by a trace.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    CachePolicy, CacheState, ScriptPresence, TaskHash, TaskKey, TurboTask,
};
use turboshard_turbo::{
    LoadedGraph, MissKind, TraceFindings, TraceMiss, TraceWanted,
};

/// The tasks that run a script, are cacheable and missed turbo's cache.
pub(in crate::commands::plan) struct MissedTasks(pub(super) BTreeSet<TaskKey>);

impl MissedTasks {
    /// Lists the graph's tasks whose hash the cache does not hold.
    pub(in crate::commands::plan) fn list_missed(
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

    /// Lists the traces the plan needs: those of the cacheable tasks that
    /// missed turbo's cache, and the newest recorded at the hash of the rest.
    pub(in crate::commands::plan) fn list_wanted(
        graph: &LoadedGraph,
        cache: &BTreeMap<TaskHash, CacheState>,
    ) -> TraceWanted {
        let missed = Self::list_missed(graph, cache);
        TraceWanted::list_wanted(&graph.graph.tasks, &missed.0)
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

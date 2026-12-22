//! The tasks that missed turbo's cache and could be skipped by a trace.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use turboshard_plan::{
    CachePolicy, CacheState, ScriptPresence, TaskHash, TaskKey, TurboTask,
};
use turboshard_turbo::{GitHead, LoadedGraph, TraceJudging};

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

    /// Gathers what judges the traces of the tasks that missed turbo's cache
    /// and of those that hit it, against the commit checked out at
    /// `reading`. A repository git cannot read, or a plan that reads no
    /// traces, has no head.
    pub(in crate::commands::plan) fn open_judging(
        graph: &LoadedGraph,
        cache: &BTreeMap<TaskHash, CacheState>,
        reading: Option<&Path>,
    ) -> TraceJudging<GitHead> {
        let missed = Self::list_missed(graph, cache);
        let head = reading.and_then(|root| {
            GitHead::read_index(root)
                .inspect_err(|error| {
                    tracing::warn!(
                        "traces: couldn't read the checkout: {error}"
                    );
                })
                .ok()
        });
        TraceJudging::list_judging(
            head,
            graph.packages.clone(),
            &graph.graph.tasks,
            &missed.0,
        )
    }
}

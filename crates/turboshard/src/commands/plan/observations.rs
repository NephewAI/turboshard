//! The observations the planner takes as input: cache hits and misses, recorded
//! durations, free runners and the run to defer to.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use turboshard_plan::{
    CacheState, FreeRunners, OtherPlan, PoolName, RecordedDuration, RunId,
    TaskHash, TaskKey,
};

use super::github::FoundRecentPlan;
use super::github::GitHubView;
use crate::commands::StoredPlan;
use turboshard_turbo::CacheLookup;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::{LoadedGraph, TaskGraph};

/// The cache, GitHub and fleet facts about the graph, in the shape the planner
/// reads them.
pub(super) struct PlanObservations {
    /// Whether the remote cache hits or misses for each task hash in the graph.
    pub(super) cache: BTreeMap<TaskHash, CacheState>,
    /// The duration that the cache recorded for each task of the recent plan,
    /// which turbo has a hit for.
    pub(super) durations: BTreeMap<TaskKey, RecordedDuration>,
    /// The number of free runners of each fixed fleet, by pool name.
    pub(super) free: BTreeMap<PoolName, FreeRunners>,
    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or the run was not found.
    pub(super) defer_to: Option<OtherPlan>,
}

impl GitHubView {
    /// Asks the cache once about the graph and recent plan hashes, then reads
    /// the plan of the run to defer to.
    #[tracing::instrument(level = "debug", skip_all)]
    pub(super) async fn observe_cache(
        self,
        graph: &LoadedGraph,
        defer_to: Option<RunId>,
    ) -> PlanObservations {
        let hashes = query_hashes(&graph.graph, self.recent.as_ref());
        let answers = graph.cache.lookup_hashes(&hashes).await;
        let other = self.find_other(&graph.cache, defer_to).await;
        PlanObservations {
            cache: collect_cache_states(&graph.graph, &answers),
            durations: collect_recorded_durations(
                &graph.graph,
                self.recent.as_ref(),
                &answers,
            ),
            free: self.free,
            defer_to: other,
        }
    }

    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or the run was not found. when `defer-to` is set and found.
    async fn find_other(
        &self,
        cache: &RemoteCache,
        defer_to: Option<RunId>,
    ) -> Option<OtherPlan> {
        let run = defer_to?;
        let hub = self.hub.as_ref().or_else(|| {
            tracing::warn!("defer-to needs GitHub, so nothing is left out");
            None
        })?;
        let StoredPlan { tasks, .. } = hub.plan_of(run, cache).await?;
        let runs = tasks
            .into_iter()
            .filter_map(|task| Some((task.id, task.hash?)))
            .collect();
        Some(OtherPlan { runs })
    }
}

/// Lists the graph's task hashes plus the recent plan's hashes for tasks that
/// still exist in the graph.
fn query_hashes(
    graph: &TaskGraph,
    recent: Option<&FoundRecentPlan>,
) -> Vec<TaskHash> {
    let mut hashes: BTreeSet<TaskHash> = graph.task_hashes().cloned().collect();
    let known = recent.iter().flat_map(|recent| &recent.plan.hashes);
    let known = known.filter(|(task, _)| graph.tasks.find_task(task).is_some());
    hashes.extend(known.map(|(_, hash)| hash.clone()));
    hashes.into_iter().collect()
}

/// Keeps the cache answers for hashes the graph has, as hit or miss.
fn collect_cache_states(
    graph: &TaskGraph,
    answers: &BTreeMap<TaskHash, CacheLookup>,
) -> BTreeMap<TaskHash, CacheState> {
    let wanted: BTreeSet<&TaskHash> = graph.task_hashes().collect();
    let asked = answers.iter();
    let wanted = asked.filter(|(hash, _)| wanted.contains(hash));
    wanted
        .map(|(hash, lookup)| (hash.clone(), lookup.into()))
        .collect()
}

/// Pairs each task of the recent plan with the duration the cache recorded for
/// its hash.
fn collect_recorded_durations(
    graph: &TaskGraph,
    recent: Option<&FoundRecentPlan>,
    answers: &BTreeMap<TaskHash, CacheLookup>,
) -> BTreeMap<TaskKey, RecordedDuration> {
    let Some(recent) = recent else {
        return BTreeMap::new();
    };
    let hashes = recent.plan.hashes.iter();
    let known =
        hashes.filter(|(task, _)| graph.tasks.find_task(task).is_some());
    let recorded = |(task, hash): (&TaskKey, &TaskHash)| {
        let duration = read_hit(answers, hash)?;
        Some((
            task.clone(),
            RecordedDuration {
                duration,
                hash: hash.clone(),
                run: recent.run.run,
            },
        ))
    };
    known.filter_map(recorded).collect()
}

/// Reads the duration a cache hit recorded, or `None` for a miss or a zero
/// duration.
fn read_hit(
    answers: &BTreeMap<TaskHash, CacheLookup>,
    hash: &TaskHash,
) -> Option<Duration> {
    match answers.get(hash)? {
        CacheLookup::Hit(duration) if !duration.is_zero() => Some(*duration),
        CacheLookup::Hit(_) | CacheLookup::Miss => None,
    }
}

#[cfg(test)]
mod observations_tests;

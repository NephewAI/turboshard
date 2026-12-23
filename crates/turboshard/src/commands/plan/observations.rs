//! The observations the planner takes as input: cache hits and misses, recorded
//! durations, free runners and the run to defer to.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use turboshard_plan::{
    CacheState, FleetCensus, OtherPlan, PoolName, RecordedDuration, TaskHash,
    TaskKey, TraceMatches,
};

use super::github::{FoundRecentPlan, GitHubView};
use turboshard_turbo::CacheLookup;
use turboshard_turbo::TaskGraph;

/// The cache, GitHub and fleet facts about the graph, in the shape the planner
/// reads them.
pub(super) struct PlanObservations {
    /// Whether the remote cache hits or misses for each task hash in the graph.
    pub(super) cache: BTreeMap<TaskHash, CacheState>,
    /// The duration that the cache recorded for each task of the recent plan,
    /// which turbo has a hit for.
    pub(super) durations: BTreeMap<TaskKey, RecordedDuration>,
    /// The runners and the queue of each fixed fleet, by pool name.
    pub(super) fleets: BTreeMap<PoolName, FleetCensus>,
    /// The tasks that the run to defer to plans, or `None` when `defer-to` is
    /// unset or the run was not found.
    pub(super) defer_to: Option<OtherPlan>,
    /// The tasks a recorded trace vouches for, which the plan finds after the
    /// graph is hashed; none until then.
    pub(super) traces: TraceMatches,
}

impl GitHubView {
    /// Shapes the cache's answers about the graph and recent plan hashes, and
    /// the GitHub facts, as the planner reads them.
    pub(super) fn into_observations(
        self,
        graph: &TaskGraph,
    ) -> PlanObservations {
        PlanObservations {
            cache: collect_cache_states(graph, &self.answers),
            durations: collect_recorded_durations(
                graph,
                self.recent.as_ref(),
                &self.answers,
            ),
            fleets: self.fleets,
            defer_to: self.deferred,
            traces: TraceMatches::default(),
        }
    }
}

/// Keeps the cache answers for hashes the graph has, as hit or miss.
pub(in crate::commands::plan) fn collect_cache_states(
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
        Some((task.clone(), recent.record_duration(task, hash, duration)))
    };
    known.filter_map(recorded).collect()
}

impl FoundRecentPlan {
    /// Builds the duration that the cache recorded for the task's hash, with
    /// the pool of the shard that ran the task in this plan.
    fn record_duration(
        &self,
        task: &TaskKey,
        hash: &TaskHash,
        duration: Duration,
    ) -> RecordedDuration {
        RecordedDuration {
            duration,
            pool: self.plan.find_pool(task).cloned(),
            hash: hash.clone(),
            run: self.run.run,
        }
    }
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

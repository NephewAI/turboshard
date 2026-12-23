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
    /// The duration that the cache recorded for each task, at its hash in the
    /// first recent plan that turbo has a hit for.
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
    /// Shapes the cache's answers about the graph and recent plans' hashes, and
    /// the GitHub facts, as the planner reads them.
    pub(super) fn into_observations(
        self,
        graph: &TaskGraph,
    ) -> PlanObservations {
        PlanObservations {
            cache: collect_cache_states(graph, &self.answers),
            durations: collect_recorded_durations(
                graph,
                &self.recent,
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

/// Pairs each task of the graph with the duration the cache recorded for its
/// hash in the first recent plan that has a hit for it. A cancelled run, or one
/// that skipped the task, has none, so the next plan answers.
fn collect_recorded_durations(
    graph: &TaskGraph,
    recent: &[FoundRecentPlan],
    answers: &BTreeMap<TaskHash, CacheLookup>,
) -> BTreeMap<TaskKey, RecordedDuration> {
    let durations = list_recorded_durations(recent, answers);
    durations
        .into_iter()
        .filter(|(task, _)| graph.tasks.find_task(task).is_some())
        .collect()
}

/// Lists the recorded duration of each task of the recent plans, each with the
/// pool that ran the task at that hash.
fn list_recorded_durations(
    recent: &[FoundRecentPlan],
    answers: &BTreeMap<TaskHash, CacheLookup>,
) -> BTreeMap<TaskKey, RecordedDuration> {
    let pools = index_ran_pools(recent);
    let last_first = recent.iter().rev();
    let listed = last_first.flat_map(|found| {
        let hashes = found.plan.hashes.iter();
        hashes.map(|(task, hash)| (found.run.run, task, hash))
    });
    let recorded = listed.filter_map(|(run, task, hash)| {
        let record = RecordedDuration {
            duration: read_hit(answers, hash)?,
            pool: pools.get(hash).map(|pool| (*pool).clone()),
            hash: hash.clone(),
            run,
        };
        Some((task.clone(), record))
    });
    recorded.collect()
}

/// Maps each task hash that a shard of the recent plans ran to the pool of that
/// shard. A plan leaves out the tasks that hit the cache, so the plan that
/// ran the task names the pool.
fn index_ran_pools(
    recent: &[FoundRecentPlan],
) -> BTreeMap<&TaskHash, &PoolName> {
    let shards = recent.iter().rev().flat_map(|found| &found.plan.shards);
    let ran = shards.flat_map(|shard| {
        let hashes = shard.tasks.iter().filter_map(|task| task.hash.as_ref());
        hashes.map(|hash| (hash, &shard.pool))
    });
    ran.collect()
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

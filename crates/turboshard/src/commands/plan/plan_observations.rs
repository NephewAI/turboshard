//! The planner's request, from the graph, the cache's answers and the config.

use std::collections::{BTreeMap, BTreeSet};

use turboshard_plan::{
    CacheState, DurationMillis, FreeRunners, OtherPlan, PlanError, PlanRequest,
    PoolName, RecordedDuration, RunId, TaskHash, TaskKey,
};

use super::github_view::GitHubView;
use super::github::{Recent, RunsPlan};
use crate::actions::api::RunId as ApiRunId;
use crate::commands::PlanInputs;
use turboshard_config::SelectedProfile;
use turboshard_setups::RunContext as Workflow;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::cache::{CacheLookup, HashAnswers};
use turboshard_turbo::graph::{LoadedGraph, TaskGraph};

/// What the cache, GitHub and the fleets say, as the planner takes it.
pub(super) struct PlanObservations {
    /// Hit or miss for each hash the graph has.
    cache: BTreeMap<TaskHash, CacheState>,
    /// The cache's recorded duration for each task of the recent plan.
    durations: BTreeMap<TaskKey, RecordedDuration>,
    /// Free runners of each fixed fleet.
    free: BTreeMap<PoolName, FreeRunners>,
    /// The tasks the run to defer to plans.
    defer_to: Option<OtherPlan>,
}

impl GitHubView {
    /// One cache query for the graph and recent plan, then the run to defer to.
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

    /// The tasks the run to defer to plans, when `defer-to` is set and found.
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
        let RunsPlan { tasks } = hub.plan_of(ApiRunId(run.0), cache).await?;
        let runs = tasks
            .into_iter()
            .filter_map(|task| Some((task.id, task.hash?)))
            .collect();
        Some(OtherPlan { runs })
    }
}

/// The graph's hashes, and the recent plan's for tasks the graph has.
fn query_hashes(graph: &TaskGraph, recent: Option<&Recent>) -> Vec<TaskHash> {
    let mut hashes: BTreeSet<TaskHash> = graph.task_hashes().cloned().collect();
    let known = recent.iter().flat_map(|recent| &recent.plan.hashes);
    let known = known.filter(|(task, _)| graph.tasks.find_task(task).is_some());
    hashes.extend(known.map(|(_, hash)| hash.clone()));
    hashes.into_iter().collect()
}

/// The request, with each input where the planner reads it.
pub(super) fn build_request(
    inputs: &PlanInputs,
    selected: &SelectedProfile<'_>,
    workflow: &Workflow,
    graph: &TaskGraph,
    observed: PlanObservations,
) -> Result<PlanRequest, PlanError> {
    let run = turboshard_plan::RunContext::from(workflow);
    Ok(PlanRequest {
        tasks: selected.tags.tag_tasks(graph.tasks.clone()),
        pools: selected.pools.clone(),
        capabilities: selected.capabilities.clone(),
        selection: inputs.with_scope(selected.selection),
        weights: selected.weights.clone(),
        units: selected.units,
        env: selected.env.clone(),
        overlays: selected.render_overlays(&inputs.vars.0, &run)?,
        max: selected.max,
        shards: inputs.shards,
        cache: observed.cache,
        durations: observed.durations,
        free: observed.free,
        vars: inputs.vars.0.clone(),
        run,
        force: inputs.force.into(),
        defer_to: observed.defer_to,
        explain: inputs.explain.0.clone(),
    })
}

/// Hit or miss for each hash the graph has.
fn collect_cache_states(
    graph: &TaskGraph,
    answers: &HashAnswers,
) -> BTreeMap<TaskHash, CacheState> {
    let wanted: BTreeSet<&TaskHash> = graph.task_hashes().collect();
    let asked = answers.0.iter();
    let wanted = asked.filter(|(hash, _)| wanted.contains(hash));
    wanted
        .map(|(hash, lookup)| (hash.clone(), lookup.into()))
        .collect()
}

/// The cache's recorded duration for each task's hash in the recent plan.
fn collect_recorded_durations(
    graph: &TaskGraph,
    recent: Option<&Recent>,
    answers: &HashAnswers,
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
                run: RunId(recent.run.run.0),
            },
        ))
    };
    known.filter_map(recorded).collect()
}

/// The duration a hit recorded, when it recorded one.
fn read_hit(answers: &HashAnswers, hash: &TaskHash) -> Option<DurationMillis> {
    match answers.0.get(hash)? {
        CacheLookup::Hit(duration) if duration.0 > 0 => Some(*duration),
        CacheLookup::Hit(_) | CacheLookup::Miss => None,
    }
}

#[cfg(test)]
mod tests;

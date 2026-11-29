//! The planner's request, from the graph, the cache's answers and the config.

use std::collections::{BTreeMap, BTreeSet};

use super::identity::RunIdentity;
use turboshard_plan::{
    CacheState, DurationMillis, OtherPlan, PlanError, PlanRequest,
    RecordedDuration, RunId, TaskHash, TaskKey,
};

use super::gather::Found;
use super::github::{Recent, RunsPlan};
use crate::actions::api::RunId as ApiRunId;
use crate::commands::PlanInputs;
use turboshard_config::SelectedProfile;
use turboshard_setups::RunContext as Workflow;
use turboshard_turbo::cache::{Answers, Lookup};
use turboshard_turbo::graph::Graph;

/// One cache query for the graph and recent plan, then the run to defer to.
pub(super) async fn ask_cache(
    found: &Found,
    inputs: &PlanInputs,
) -> (Answers, Option<OtherPlan>) {
    let hashes = query_hashes(&found.graph.graph, found.recent.as_ref());
    let answers = found.cache.query(&hashes).await;
    (answers, find_other(found, inputs.defer_to).await)
}

/// The graph's hashes, and the recent plan's for tasks the graph has.
fn query_hashes(graph: &Graph, recent: Option<&Recent>) -> Vec<TaskHash> {
    let mut hashes: BTreeSet<TaskHash> = graph.task_hashes().cloned().collect();
    let known = recent.iter().flat_map(|recent| &recent.plan.hashes);
    let known = known.filter(|(task, _)| graph.tasks.find_task(task).is_some());
    hashes.extend(known.map(|(_, hash)| hash.clone()));
    hashes.into_iter().collect()
}

/// The tasks the run to defer to plans, when `defer-to` is set and found.
async fn find_other(
    found: &Found,
    defer_to: Option<RunId>,
) -> Option<OtherPlan> {
    let run = defer_to?;
    let hub = found.hub.as_ref().or_else(|| {
        tracing::warn!("defer-to needs GitHub, so nothing is left out");
        None
    })?;
    let RunsPlan { tasks } = hub.plan_of(ApiRunId(run.0), &found.cache).await?;
    let runs = tasks
        .into_iter()
        .filter_map(|task| Some((task.id, task.hash?)))
        .collect();
    Some(OtherPlan { runs })
}

/// The request, with each input where the planner reads it.
pub(super) fn build_request(
    inputs: &PlanInputs,
    selected: &SelectedProfile<'_>,
    workflow: &Workflow,
    found: &Found,
    asked: (Answers, Option<OtherPlan>),
) -> Result<PlanRequest, PlanError> {
    let (answers, other) = asked;
    let run = RunIdentity::of(workflow);
    let vars = inputs.vars.0.clone();
    let graph = &found.graph.graph;
    Ok(PlanRequest {
        tasks: graph.tasks.clone(),
        pools: selected.pools.clone(),
        capabilities: selected.capabilities.clone(),
        selection: selected.selection,
        weights: selected.weights.clone(),
        units: selected.units,
        env: selected.env.clone(),
        overlays: selected.overlay_map(&vars, &run)?,
        max: selected.max,
        cache: cache_states(graph, &answers),
        durations: recorded_durations(graph, found.recent.as_ref(), &answers),
        free: found.free.clone(),
        vars,
        run,
        force: inputs.force.into(),
        sample: inputs.sample.into(),
        defer_to: other,
        explain: inputs.explain.0.clone(),
    })
}

/// Hit or miss for each hash the graph has.
fn cache_states(
    graph: &Graph,
    answers: &Answers,
) -> BTreeMap<TaskHash, CacheState> {
    let wanted: BTreeSet<&TaskHash> = graph.task_hashes().collect();
    let asked = answers.0.iter();
    let wanted = asked.filter(|(hash, _)| wanted.contains(hash));
    wanted
        .map(|(hash, lookup)| (hash.clone(), lookup.into()))
        .collect()
}

/// The cache's recorded duration for each task's hash in the recent plan.
fn recorded_durations(
    graph: &Graph,
    recent: Option<&Recent>,
    answers: &Answers,
) -> BTreeMap<TaskKey, RecordedDuration> {
    let Some(recent) = recent else {
        return BTreeMap::new();
    };
    let hashes = recent.plan.hashes.iter();
    let known =
        hashes.filter(|(task, _)| graph.tasks.find_task(task).is_some());
    let recorded = |(task, hash): (&TaskKey, &TaskHash)| {
        let duration = hit(answers, hash)?;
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
fn hit(answers: &Answers, hash: &TaskHash) -> Option<DurationMillis> {
    match answers.0.get(hash)? {
        Lookup::Hit(duration) if duration.0 > 0 => Some(*duration),
        Lookup::Hit(_) | Lookup::Miss => None,
    }
}

#[cfg(test)]
mod tests;

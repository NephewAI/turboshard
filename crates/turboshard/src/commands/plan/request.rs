//! The function that assembles the planner's request from the config, the
//! inputs and the observations.

use turboshard_plan::{PlanError, PlanRequest};

use super::observations::PlanObservations;
use crate::commands::PlanInputs;
use turboshard_config::SelectedProfile;
use turboshard_setups::RunContext as Workflow;
use turboshard_turbo::LoadedGraph;

/// Builds the planner request, letting the action inputs override the selected
/// profile where both set a value.
pub(super) fn build_request(
    inputs: &PlanInputs,
    selected: &SelectedProfile<'_>,
    workflow: &Workflow,
    graph: &LoadedGraph,
    observed: PlanObservations,
) -> Result<PlanRequest, PlanError> {
    let run = turboshard_plan::RunContext::from(workflow);
    Ok(PlanRequest {
        tasks: graph.graph.tasks.clone(),
        pools: selected.pools.clone(),
        capabilities: selected.capabilities.clone(),
        selection: selected.selection.with_run(inputs.scope),
        weights: selected.weights.clone(),
        failure_rates: selected.failure_rates.clone(),
        failure_threshold: selected.failure_threshold,
        task_ram: selected.task_ram.cloned(),
        units: selected.units,
        env: selected.env.clone(),
        overlays: selected.render_overlays(&inputs.vars.0, &run)?,
        max: selected.max,
        wall_target: selected.wall_target,
        min_shard_work: selected.min_shard_work,
        shards: inputs.shards,
        cache: observed.cache,
        durations: observed.durations,
        free: observed.fleets.free,
        offline: observed.fleets.offline,
        vars: inputs.vars.0.clone(),
        run,
        force: inputs.force,
        defer_to: observed.defer_to,
        explain: inputs.explain.0.clone(),
        sparse: selected.sparse.cloned(),
        traces: observed.traces,
        workspace: graph.packages.clone(),
    })
}

//! The planner's input, and the entry point.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};

use crate::cache::{CacheForce, CacheState, OtherPlan, RecordedDuration};
use crate::capability_set::CapabilitySet;
use crate::env_overlay::{EnvTemplates, OverlayMap};
use crate::free_fleet::FreeRunners;
use crate::max_runners::MaxRunners;
use crate::names::{JobGroup, PoolName, TaskHash};
use crate::plan_error::PlanError;
use crate::plan_layout::PlanLayout;
use crate::plan_rules::DeferLayer;
use crate::prepared_request::PreparedRequest;
use crate::runner_pool::RunnerPool;
use crate::select_settings::SelectSettings;
use crate::selected_tasks::SelectedTasks;
use crate::shard_count::ShardCount;
use crate::shard_plan::ShardPlan;
use crate::task::{TaskKey, TaskList};
use crate::task_explanation::TaskExplainer;
use crate::template_context::{RunContext, TemplateVars};
use crate::weight_rules::WeightRules;

/// Everything the planner decides with, owned.
///
/// # Examples
///
/// ```
/// use turboshard_plan::PlanRequest;
///
/// let plan = PlanRequest::default().plan_shards().unwrap();
/// assert!(plan.shards.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, TypeGenerator)]
pub struct PlanRequest {
    /// The task graph, ordered by id.
    pub tasks: TaskList,
    /// The profile's pools, in config order.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub pools: Vec<RunnerPool>,
    /// The config's capabilities.
    pub capabilities: CapabilitySet,
    /// Which planned tasks stay.
    pub selection: SelectSettings,
    /// Fallback weights.
    pub weights: WeightRules,
    /// Which tasks share a shard.
    pub units: crate::unit_rules::UnitRules,
    /// The config's run-wide `env`.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: EnvTemplates,
    /// The config's overlays.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub overlays: OverlayMap,
    /// The most runners a group may start, from the input or the config.
    pub max: Option<MaxRunners>,
    /// Runners each group wants: the formula, a fixed count or per unit.
    pub shards: ShardCount,
    /// The remote cache's answers, by hash.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub cache: BTreeMap<TaskHash, CacheState>,
    /// Durations recorded for older hashes of tasks, by task.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub durations: BTreeMap<TaskKey, RecordedDuration>,
    /// Free runners of each fixed fleet.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub free: BTreeMap<PoolName, FreeRunners>,
    /// The `vars` input.
    #[generator(produce::<TemplateVars>().with().len(0usize..=3))]
    pub vars: TemplateVars,
    /// The run being planned.
    pub run: RunContext,
    /// Whether the run is forced past the cache.
    pub force: CacheForce,
    /// The other run's plan, for `defer-to`.
    pub defer_to: Option<OtherPlan>,
    /// Tasks to explain.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub explain: Vec<TaskKey>,
}

impl PlanRequest {
    /// The position of a pool name.
    pub(crate) fn pool_index(&self, name: &PoolName) -> Option<usize> {
        self.pools.iter().position(|pool| pool.name == *name)
    }

    /// The job groups of the pools, in order of first appearance.
    pub(crate) fn job_groups(&self) -> Vec<JobGroup> {
        let pools = &self.pools;
        let first = |at: &usize, pool: &RunnerPool| {
            pools.iter().position(|other| other.group == pool.group)
                == Some(*at)
        };
        let firsts = pools.iter().enumerate();
        let firsts = firsts.filter(|(at, pool)| first(at, pool));
        firsts.map(|(_, pool)| pool.group.clone()).collect()
    }

    /// Plans the request: select, weigh, units, routing, pack, place, output.
    pub fn plan_shards(&self) -> Result<ShardPlan, PlanError> {
        let prepared = PreparedRequest::try_from(self)?;
        let (selected, rules) = SelectedTasks::solve_selection(&prepared);
        let weights = rules.task_weights();
        let (stay, left) = (
            rules.list_layer_tasks(DeferLayer::Stay),
            rules.list_layer_tasks(DeferLayer::Left),
        );
        let build = |tasks: &[usize]| {
            PlanLayout::build_layout(&prepared, &rules, &weights, tasks)
        };
        let layout = build(&stay)?;
        let left_layout = if left.is_empty() {
            None
        } else {
            Some(build(&left)?)
        };
        let explainer = TaskExplainer {
            prepared: &prepared,
            selected: &selected,
            layout: &layout,
            left: &left,
        };
        let explanations = explainer.explain_all();
        Ok(ShardPlan::assemble_plan(
            &prepared,
            &selected,
            layout,
            left_layout,
            explanations,
        ))
    }
}

#[cfg(test)]
mod tests;

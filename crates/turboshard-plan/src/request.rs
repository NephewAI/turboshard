//! The planner's input, and the entry point.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};

use crate::cache::{
    CacheForce, CacheState, OtherPlan, RecordedDuration, TaskSample,
};
use crate::capability::CapabilitySet;
use crate::context::{RunContext, TemplateVars};
use crate::defer::DeferSplit;
use crate::error::PlanError;
use crate::explain::TaskExplainer;
use crate::free::FreeRunners;
use crate::layout::PlanLayout;
use crate::max::MaxRunners;
use crate::names::{PoolName, TaskHash};
use crate::overlay::{EnvTemplates, OverlayMap};
use crate::plan::ShardPlan;
use crate::pool::RunnerPool;
use crate::prepared::PreparedRequest;
use crate::select::TaskSelector;
use crate::selection::SelectSettings;
use crate::task::{TaskKey, TurboTask};
use crate::weights::WeightRules;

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
    /// The task graph, by id.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub tasks: BTreeMap<TaskKey, TurboTask>,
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
    /// Keep every nth planned task.
    pub sample: TaskSample,
    /// The other run's plan, for `defer-to`.
    pub defer_to: Option<OtherPlan>,
    /// Tasks to explain.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub explain: Vec<TaskKey>,
}

impl PlanRequest {
    /// Plans the request: select, weigh, units, routing, pack, place, output.
    pub fn plan_shards(&self) -> Result<ShardPlan, PlanError> {
        let prepared = PreparedRequest::new(self)?;
        let selected = TaskSelector::new(&prepared.graph, self).select_tasks();
        let deferral = DeferSplit::split_kept(&prepared, &selected.kept);
        let layout = PlanLayout::build_layout(&prepared, &deferral.stay)?;
        let left = if deferral.left.is_empty() {
            None
        } else {
            Some(PlanLayout::build_layout(&prepared, &deferral.left)?)
        };
        let explainer = TaskExplainer {
            prepared: &prepared,
            selected: &selected,
            layout: &layout,
            left: &deferral.left,
        };
        let explanations = explainer.explain_all();
        Ok(ShardPlan::assemble_plan(
            &prepared,
            &selected,
            layout,
            left,
            explanations,
        ))
    }
}

#[cfg(test)]
mod tests;

//! The planner's input, and the entry point.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};

use crate::cache::{CacheState, Force, OtherPlan, Recorded, Sample};
use crate::capability::Capabilities;
use crate::context::{RunContext, Vars};
use crate::defer::Deferral;
use crate::error::PlanError;
use crate::explain::Explainer;
use crate::free::FreeRunners;
use crate::layout::Layout;
use crate::max::Max;
use crate::names::{PoolName, TaskHash};
use crate::overlay::{EnvTemplates, Overlays};
use crate::plan::Plan;
use crate::pool::Pool;
use crate::prepared::Prepared;
use crate::select::Selector;
use crate::selection::Selection;
use crate::task::{Task, TaskKey};
use crate::units::UnitData;
use crate::weights::Weights;

/// Everything the planner decides with, owned.
///
/// # Examples
///
/// ```
/// use turboshard_plan::PlanRequest;
///
/// let plan = PlanRequest::default().plan().unwrap();
/// assert!(plan.shards.is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, TypeGenerator)]
pub struct PlanRequest {
    /// The task graph, by id.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub tasks: BTreeMap<TaskKey, Task>,
    /// The profile's pools, in config order.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub pools: Vec<Pool>,
    /// The config's capabilities.
    pub capabilities: Capabilities,
    /// Which planned tasks stay.
    pub selection: Selection,
    /// Fallback weights.
    pub weights: Weights,
    /// Which tasks share a shard.
    pub units: crate::unit_rules::Units,
    /// The config's run-wide `env`.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: EnvTemplates,
    /// The config's overlays.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub overlays: Overlays,
    /// The most runners a group may start, from the input or the config.
    pub max: Option<Max>,
    /// The remote cache's answers, by hash.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub cache: BTreeMap<TaskHash, CacheState>,
    /// Durations recorded for older hashes of tasks, by task.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub durations: BTreeMap<TaskKey, Recorded>,
    /// Free runners of each fixed fleet.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub free: BTreeMap<PoolName, FreeRunners>,
    /// The `vars` input.
    #[generator(produce::<Vars>().with().len(0usize..=3))]
    pub vars: Vars,
    /// The run being planned.
    pub run: RunContext,
    /// Whether the run is forced past the cache.
    pub force: Force,
    /// Keep every nth planned task.
    pub sample: Sample,
    /// The other run's plan, for `defer-to`.
    pub defer_to: Option<OtherPlan>,
    /// Tasks to explain.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub explain: Vec<TaskKey>,
}

impl PlanRequest {
    /// Plans the request: select, needs, weigh, units, routing, count, pack, place, output.
    pub fn plan(&self) -> Result<Plan, PlanError> {
        let prepared = Prepared::new(self)?;
        let selected = Selector::new(&prepared.graph, self).run();
        let deferral = Deferral::split(&prepared, &selected.kept);
        let layout = Layout::build(&prepared, &deferral.stay)?;
        let left = if deferral.left.is_empty() {
            None
        } else {
            Some(Layout::build(&prepared, &deferral.left)?)
        };
        let explainer = Explainer {
            prepared: &prepared,
            selected: &selected,
            layout: &layout,
            left: &deferral.left,
        };
        let explanations = explainer.all();
        Ok(Plan::assemble(
            &prepared,
            &selected,
            layout,
            left,
            explanations,
        ))
    }
}

impl UnitData {
    /// The units as reported.
    pub(crate) fn reported(units: &[Self]) -> Vec<crate::units::Unit> {
        units.iter().map(|unit| unit.unit.clone()).collect()
    }
}

#[cfg(test)]
mod tests;

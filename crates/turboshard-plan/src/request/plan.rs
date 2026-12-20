//! The [`PlanRequest`] input type and the `plan_shards` entry point that turns
//! it into a plan.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};

use crate::error::PlanError;
use crate::names::{JobGroup, PoolName, TaskHash};
use crate::request::cache::{
    CacheForce, CacheState, OtherPlan, RecordedDuration,
};
use crate::request::overlay::{EnvTemplates, OverlayMap};
use crate::request::prepared::PreparedRequest;
use crate::request::sparse::{SparseCheckout, WorkspaceLayout};
use crate::request::traces::TraceMatches;
use crate::rules::datalog::DeferLayer;
use crate::rules::failure::{FailureRates, FailureThreshold};
use crate::rules::select::SelectSettings;
use crate::rules::weights::WeightRules;
use crate::runners::capabilities::CapabilitySet;
use crate::runners::fleet::FreeRunners;
use crate::runners::max::MaxRunners;
use crate::runners::pool::RunnerPool;
use crate::shards::context::{RunContext, TemplateVars};
use crate::shards::count::ShardCount;
use crate::shards::layout::PlanLayout;
use crate::shards::plan::ShardPlan;
use crate::tasks::explanation::TaskExplainer;
use crate::tasks::input::{TaskKey, TaskList};
use crate::tasks::selected::SelectedTasks;

/// # Planner Input
///
/// Everything the planner needs to build a plan: the task graph, the runner
/// pools, the rules, the cache answers and the run's context. The binary builds
/// it from the action inputs, the config, turbo and GitHub.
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
    /// The tasks that turbo reports, ordered by task id.
    pub tasks: TaskList,
    /// The pools of the chosen runner profile, in config order.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub pools: Vec<RunnerPool>,
    /// The capabilities that the config defines.
    pub capabilities: CapabilitySet,
    /// The rules that decide which planned tasks stay in this run.
    pub selection: SelectSettings,
    /// The rules that give weights to tasks that turbo has no recorded duration
    /// for.
    pub weights: WeightRules,
    /// The chance that each task fails, which with the threshold decides the
    /// tasks that start first.
    pub failure_rates: FailureRates,
    /// The cost per failure under which a task starts first; zero starts
    /// none first.
    pub failure_threshold: FailureThreshold,
    /// The rules that decide which tasks share a shard.
    pub units: crate::rules::units::UnitRules,
    /// The run-wide `env` from the config, as templates keyed by variable name.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: EnvTemplates,
    /// The config's environment overlays, keyed by overlay name.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub overlays: OverlayMap,
    /// The most runners a group may start, from the action input or the config.
    /// `None` means no cap.
    pub max: Option<MaxRunners>,
    /// How many runners each group wants: the duration formula, a fixed count
    /// or one per unit.
    pub shards: ShardCount,
    /// The time each shard should finish within, as the config's
    /// `wall-target-seconds` sets it. With a target, free pools take work up to
    /// it before paid pools take any. `None` packs the shards evenly.
    #[generator(
        produce::<Option<u16>>()
            .map_gen(|s| s.map(|s| Duration::from_secs(u64::from(s))))
    )]
    pub wall_target: Option<Duration>,
    /// The least planned work that each runner of an `auto` group should get,
    /// as the config's `min-shard-seconds` sets it, in seconds scaled by the
    /// pool's time factor. A group gets at most its work divided by this many
    /// runners, and at least one. Zero sets no cap.
    #[generator(
        produce::<u16>().map_gen(|s| Duration::from_secs(u64::from(s)))
    )]
    pub min_shard_work: Duration,
    /// The remote cache's answer for each task hash.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=8))]
    pub cache: BTreeMap<TaskHash, CacheState>,
    /// Durations recorded for older hashes of a task, keyed by task.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=6))]
    pub durations: BTreeMap<TaskKey, RecordedDuration>,
    /// The number of free runners in each fixed-fleet pool, keyed by pool name.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=3))]
    pub free: BTreeMap<PoolName, FreeRunners>,
    /// The fixed-fleet pools whose probe listed runners but none online. Their
    /// shards queue on another pool when the class has one that queues.
    #[generator(produce::<BTreeSet<_>>().with().len(0usize..=3))]
    pub offline: BTreeSet<PoolName>,
    /// The `vars` action input, which templates can reference.
    #[generator(produce::<TemplateVars>().with().len(0usize..=3))]
    pub vars: TemplateVars,
    /// The GitHub run that is being planned.
    pub run: RunContext,
    /// Whether the run bypasses the remote cache.
    pub force: CacheForce,
    /// The plan of the other run that a `defer-to` rule defers tasks to. `None`
    /// means no deferral.
    pub defer_to: Option<OtherPlan>,
    /// The tasks to explain in the plan, as if asked with the `explain` input.
    /// Empty explains none.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub explain: Vec<TaskKey>,
    /// The config's `sparse-checkout`. `None` leaves every shard with a full
    /// checkout.
    pub sparse: Option<SparseCheckout>,
    /// The tasks a recorded trace vouches for, and what to do with them.
    pub traces: TraceMatches,
    /// The packages of the repository, from which each shard's sparse checkout
    /// takes its directories.
    pub workspace: WorkspaceLayout,
}

impl PlanRequest {
    /// Returns the position of the pool with this name, if the profile has one.
    pub(crate) fn pool_index(&self, name: &PoolName) -> Option<usize> {
        self.pools.iter().position(|pool| pool.name == *name)
    }

    /// Returns the job groups of the pools, in order of first appearance.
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

    /// # Plan Shards
    ///
    /// Plans the request in order: it selects tasks, weighs them, forms units,
    /// routes them to pools, packs them into shards, places the shards on
    /// runners and builds the output. It fails with a [`PlanError`] when a tag,
    /// template or pool is invalid or when no pool can serve a task.
    pub fn plan_shards(&self) -> Result<ShardPlan, PlanError> {
        let prepared = PreparedRequest::try_from(self)?;
        let (selected, rules) = SelectedTasks::solve_selection(&prepared);
        let (stay, left) = (
            rules.list_layer_tasks(DeferLayer::Stay),
            rules.list_layer_tasks(DeferLayer::Left),
        );
        let build = |tasks: &[usize]| {
            PlanLayout::build_layout(&prepared, &rules, tasks)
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
mod plan_tests;

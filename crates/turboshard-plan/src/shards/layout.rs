//! The [`PlanLayout`] type: kept tasks turned into units, classes, runners and
//! shards.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::PlanError;
use crate::names::CapName;
use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::{PlanRules, group_pairs};
use crate::runners::placed::PlacedRunners;
use crate::runners::routing::RoutingClass;
use crate::shards::plan::{PlannedTask, ShardRef};
use crate::shards::runner::{RunnerShard, ShardDraft, ShardRenderer};
use crate::shards::unit::{ShardUnit, UnitIndex};
use crate::tasks::input::TaskKey;
use crate::tasks::weight::TaskWeight;

/// Maps each planned task to its unit and its shard.
type TaskPlaces = BTreeMap<TaskKey, (UnitIndex, ShardRef)>;

/// The result of the planner's steps from kept tasks to shards, which also
/// feeds the explanations.
pub(crate) struct PlanLayout {
    /// The units, in order.
    pub(crate) units: Vec<ShardUnit>,
    /// The routing classes.
    pub(crate) classes: Vec<RoutingClass>,
    /// The pool that each class's runners come from.
    pub(crate) placed: PlacedRunners,
    /// The shards, ordered by group in config order and then by position.
    pub(crate) shards: Vec<RunnerShard>,
    /// The planned tasks, sorted by id.
    pub(crate) tasks: Vec<PlannedTask>,
}

impl PlanLayout {
    /// Runs the steps from the kept tasks through units, classes and runners to
    /// the rendered shards.
    pub(crate) fn build_layout(
        prepared: &PreparedRequest<'_>,
        rules: &PlanRules,
        weights: &[TaskWeight],
        kept: &[usize],
    ) -> Result<Self, PlanError> {
        let units = ShardUnit::form_units(prepared, rules, kept);
        let classes = RoutingClass::form_classes(prepared, &units)?;
        let request = prepared.request;
        let runners = PlacedRunners::place_runners(
            &classes,
            &request.pools,
            &request.free,
            request.max,
            request.shards,
        )?;
        let drafts = Self::deal_drafts(prepared, &units, &classes, &runners);
        let renderer = ShardRenderer { prepared, weights };
        let shards = renderer.render_shards(drafts)?;
        let spots = Self::place_tasks(&shards, &units);
        let needs = group_pairs(rules.task_needs.iter().cloned());
        let mut tasks: Vec<PlannedTask> = kept
            .iter()
            .filter_map(|at| {
                let own = needs.get(at);
                Self::build_planned_task(prepared, weights, own, &spots, *at)
            })
            .collect();
        tasks.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            units,
            classes,
            placed: runners,
            shards,
            tasks,
        })
    }

    /// Deals each class's units onto its runners and drops the shards left
    /// empty.
    fn deal_drafts<'p>(
        prepared: &'p PreparedRequest<'_>,
        units: &[ShardUnit],
        classes: &[RoutingClass],
        placed: &PlacedRunners,
    ) -> Vec<ShardDraft<'p>> {
        let request = prepared.request;
        let classes = classes.iter().zip(&placed.runners);
        classes
            .flat_map(|(class, runners)| {
                let pools = runners.iter().filter_map(|at| {
                    Some(ShardDraft::new(*at, request.pools.get(*at)?))
                });
                let mut drafts: Vec<ShardDraft<'p>> = pools.collect();
                class.pack_units(units, &mut drafts, &request.capabilities);
                drafts.retain(|draft| !draft.units.is_empty());
                drafts
            })
            .collect()
    }

    /// Maps each planned task to its unit and shard.
    fn place_tasks(shards: &[RunnerShard], units: &[ShardUnit]) -> TaskPlaces {
        let seats = shards
            .iter()
            .flat_map(|shard| shard.units.iter().map(move |at| (shard, at)));
        seats
            .flat_map(|(shard, at)| {
                let tasks = units.get(*at).into_iter().flat_map(|u| &u.tasks);
                let shard = ShardRef {
                    group: shard.entry.group.clone(),
                    index: shard.entry.index,
                };
                tasks.map(move |task| {
                    (task.clone(), (UnitIndex(*at), shard.clone()))
                })
            })
            .collect()
    }

    /// Builds one planned task with its unit and shard, or `None` when the task
    /// is not placed.
    fn build_planned_task(
        prepared: &PreparedRequest<'_>,
        weights: &[TaskWeight],
        needs: Option<&BTreeSet<CapName>>,
        places: &TaskPlaces,
        at: usize,
    ) -> Option<PlannedTask> {
        let (id, task) = prepared.find_task_at(at)?;
        let (unit, shard) = places.get(id)?;
        Some(PlannedTask {
            id: id.clone(),
            hash: task.hash.clone(),
            hash_reason: task.hash_reason.clone(),
            cache: prepared.resolve_cache_state(task),
            tags: task.all_tags().cloned().collect(),
            needs: needs.into_iter().flatten().cloned().collect(),
            weight: weights.get(at)?.clone(),
            unit: *unit,
            shard: shard.clone(),
        })
    }
}

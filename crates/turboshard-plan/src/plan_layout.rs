//! A layout: kept tasks turned into units, classes, runners and shards.

mod task_places;

use std::collections::BTreeSet;

use crate::fill_drafts::fill_drafts;
use crate::names::CapName;
use crate::placed_runners::PlacedRunners;
use crate::plan_error::PlanError;
use crate::plan_rules::{PlanRules, group_pairs};
use crate::prepared_request::PreparedRequest;
use crate::routing_class::RoutingClass;
use crate::runner_shard::{RunnerShard, ShardDraft, ShardRenderer};
use crate::shard_plan::PlannedTask;
use crate::shard_unit::ShardUnit;
use crate::task_weight::TaskWeight;
use task_places::TaskPlaces;

/// The planner's steps from kept tasks to shards, and what explain needs.
pub(crate) struct PlanLayout {
    /// The units, in order.
    pub(crate) units: Vec<ShardUnit>,
    /// The routing classes.
    pub(crate) classes: Vec<RoutingClass>,
    /// Where each class's runners come from.
    pub(crate) placed: PlacedRunners,
    /// The shards, by group in config order, then position.
    pub(crate) shards: Vec<RunnerShard>,
    /// The planned tasks, sorted by id.
    pub(crate) tasks: Vec<PlannedTask>,
}

impl PlanLayout {
    /// Runs the steps from the units to the rendered shards.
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
        let spots = TaskPlaces::from_shards(&shards, &units);
        let needs = group_pairs(rules.task_needs.iter().cloned());
        let mut tasks: Vec<PlannedTask> = kept
            .iter()
            .filter_map(|at| {
                let own = needs.get(at);
                Self::placed_task(prepared, weights, own, &spots, *at)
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

    /// Deals each class's units onto its runners, dropping the empty ones.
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
                fill_drafts(class, units, &mut drafts, &request.capabilities);
                drafts.retain(|draft| !draft.units.is_empty());
                drafts
            })
            .collect()
    }

    /// One kept task with its unit and shard.
    fn placed_task(
        prepared: &PreparedRequest<'_>,
        weights: &[TaskWeight],
        needs: Option<&BTreeSet<CapName>>,
        places: &TaskPlaces,
        at: usize,
    ) -> Option<PlannedTask> {
        let (id, task) = prepared.task_at(at)?;
        let place = places.find_place(id)?;
        Some(PlannedTask {
            id: id.clone(),
            hash: task.hash.clone(),
            hash_reason: task.hash_reason.clone(),
            cache: prepared.task_cache_state(task),
            tags: task.all_tags().cloned().collect(),
            needs: needs.into_iter().flatten().cloned().collect(),
            weight: weights.get(at)?.clone(),
            unit: place.unit,
            shard: place.shard.clone(),
        })
    }
}

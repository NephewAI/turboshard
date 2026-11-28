//! A layout: kept tasks turned into units, classes, runners and shards.

mod deal;
mod places;

use std::collections::BTreeSet;

use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::names::CapName;
use crate::note::PlanNote;
use crate::placement::{PlacedRunners, PoolSlot, RunnerPlacement};
use crate::plan::PlannedTask;
use crate::pool::{FleetKind, RunnerPool};
use crate::prepared::PreparedRequest;
use crate::routing::RoutingClass;
use crate::rules::{PlanRules, group_pairs};
use crate::shard::{RunnerShard, ShardRenderer};
use crate::units::ShardUnit;
use crate::weigh::TaskWeight;
use deal::UnitDealer;
use places::TaskPlaces;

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
        let placement = RunnerPlacement {
            slots: Self::pool_slots(prepared),
            classes,
        };
        let runners = placement.place_runners(prepared.request.max)?;
        let dealer = UnitDealer::new(prepared, &units);
        let drafts = dealer.deal_classes(&placement, &runners);
        let renderer = ShardRenderer::new(prepared, &units, weights);
        let shards = renderer.render_shards(drafts)?;
        let spots = TaskPlaces::from_shards(&shards, &units);
        let needs = group_pairs(rules.needs.iter().cloned());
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
            classes: placement.classes,
            placed: runners,
            shards,
            tasks,
        })
    }

    /// The warnings of the placement.
    pub(crate) fn placement_notes(&self) -> Vec<PlanNote> {
        self.placed.placement_notes().to_vec()
    }

    /// The profile's pools with each fixed fleet's free runners.
    fn pool_slots(prepared: &PreparedRequest<'_>) -> Vec<PoolSlot> {
        let request = prepared.request;
        let slot = |pool: &RunnerPool| {
            let free = request.free.get(&pool.name);
            let free = free.copied().unwrap_or(FreeRunners(0));
            let free = (pool.fleet == FleetKind::Fixed).then_some(free);
            PoolSlot {
                pool: pool.clone(),
                free,
            }
        };
        request.pools.iter().map(slot).collect()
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
            cache: prepared.standing(task),
            tags: task.all_tags().cloned().collect(),
            needs: needs.into_iter().flatten().cloned().collect(),
            weight: weights.get(at)?.clone(),
            unit: place.unit,
            shard: place.shard.clone(),
        })
    }
}

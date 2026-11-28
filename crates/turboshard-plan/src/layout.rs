//! A layout: kept tasks turned into units, classes, runners and shards.

mod deal;
mod places;

use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::note::PlanNote;
use crate::placement::{PlacedRunners, PoolSlot, RunnerPlacement};
use crate::plan::PlannedTask;
use crate::pool::{FleetKind, RunnerPool};
use crate::prepared::PreparedRequest;
use crate::routing::RoutingClass;
use crate::rules::{RuleAnswers, RuleFacts, TaskIx};
use crate::shard::{RunnerShard, ShardRenderer};
use crate::units::ShardUnit;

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
    /// Runs the steps from the rules to the rendered shards.
    pub(crate) fn build_layout(
        prepared: &PreparedRequest<'_>,
        kept: &[usize],
    ) -> Result<Self, PlanError> {
        let answers = RuleFacts::from_kept(prepared, kept).solve_rules();
        let units = ShardUnit::form_units(prepared, kept, &answers);
        let classes = RoutingClass::form_classes(prepared, &units)?;
        let placement = RunnerPlacement {
            slots: Self::pool_slots(prepared),
            classes,
        };
        let runners = placement.place_runners(prepared.request.max)?;
        let dealer = UnitDealer::new(prepared, &units);
        let drafts = dealer.deal_classes(&placement, &runners);
        let renderer = ShardRenderer::new(prepared, &units);
        let shards = renderer.render_shards(drafts)?;
        let spots = TaskPlaces::from_shards(&shards, &units);
        let mut tasks: Vec<PlannedTask> = kept
            .iter()
            .filter_map(|at| Self::placed_task(prepared, &answers, &spots, *at))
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
        answers: &RuleAnswers,
        places: &TaskPlaces,
        at: usize,
    ) -> Option<PlannedTask> {
        let node = prepared.graph.node_at(at)?;
        let needs = answers.needs.get(&TaskIx(at)).into_iter().flatten();
        let needs = needs.filter_map(|cap| prepared.names.get(cap.0).cloned());
        let place = places.find_place(node.id)?;
        Some(PlannedTask {
            id: node.id.clone(),
            hash: node.task.hash.clone(),
            hash_reason: node.task.hash_reason.clone(),
            cache: node.standing,
            tags: node.task.all_tags().cloned().collect(),
            needs: needs.collect(),
            weight: node.weight.clone(),
            unit: place.unit,
            shard: place.shard.clone(),
        })
    }
}

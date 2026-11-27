//! A layout: kept tasks turned into units, classes, runners and shards.

mod deal;
mod places;

use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::note::Note;
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::plan::PlannedTask;
use crate::pool::{Fleet, Pool};
use crate::prepared::Prepared;
use crate::routing::Class;
use crate::rules::{Answers, Facts, TaskIx};
use crate::shard::{Renderer, Shard};
use crate::units::UnitData;

use deal::Dealer;
use places::TaskPlaces;

/// The planner's steps from kept tasks to shards, and what explain needs.
pub(crate) struct Layout {
    /// The units, in order.
    pub(crate) units: Vec<UnitData>,
    /// The routing classes.
    pub(crate) classes: Vec<Class>,
    /// Where each class's runners come from.
    pub(crate) placed: PlacedRunners,
    /// The shards, by group in config order, then position.
    pub(crate) shards: Vec<Shard>,
    /// The planned tasks, sorted by id.
    pub(crate) tasks: Vec<PlannedTask>,
}

impl Layout {
    /// Runs the steps from the rules to the rendered shards.
    pub(crate) fn build(
        prepared: &Prepared<'_>,
        kept: &[usize],
    ) -> Result<Self, PlanError> {
        let answers = Facts::of(prepared, kept).solve();
        let units = UnitData::form(prepared, kept, &answers);
        let classes = Class::form(prepared, &units)?;
        let placement = Placement {
            slots: Self::slots(prepared),
            classes,
        };
        let runners = placement.place(prepared.request.max)?;
        let dealer = Dealer::new(prepared, &units);
        let drafts = dealer.deal(&placement, &runners);
        let renderer = Renderer::new(prepared, &units);
        let shards = renderer.shards(drafts)?;
        let spots = TaskPlaces::of(&shards, &units);
        let mut tasks: Vec<PlannedTask> = kept
            .iter()
            .filter_map(|at| Self::planned(prepared, &answers, &spots, *at))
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
    pub(crate) fn notes(&self) -> Vec<Note> {
        self.placed.notes().to_vec()
    }

    /// The profile's pools with each fixed fleet's free runners.
    fn slots(prepared: &Prepared<'_>) -> Vec<Slot> {
        let request = prepared.request;
        let slot = |pool: &Pool| {
            let free = request.free.get(&pool.name);
            let free = free.copied().unwrap_or(FreeRunners(0));
            let free = (pool.fleet == Fleet::Fixed).then_some(free);
            Slot {
                pool: pool.clone(),
                free,
            }
        };
        request.pools.iter().map(slot).collect()
    }

    /// One kept task with its unit and shard.
    fn planned(
        prepared: &Prepared<'_>,
        answers: &Answers,
        places: &TaskPlaces,
        at: usize,
    ) -> Option<PlannedTask> {
        let node = prepared.graph.node(at)?;
        let needs = answers.needs.get(&TaskIx(at)).into_iter().flatten();
        let needs = needs.filter_map(|cap| prepared.names.get(cap.0).cloned());
        let place = places.get(node.id)?;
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

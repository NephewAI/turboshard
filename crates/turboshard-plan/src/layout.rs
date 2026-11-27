//! A layout: kept tasks turned into units, classes, runners and shards.

use std::collections::BTreeMap;

use crate::error::PlanError;
use crate::free::FreeRunners;
use crate::names::JobGroup;
use crate::note::Note;
use crate::pack::{Demand, Lane, Packing};
use crate::placement::{PlacedRunners, Placement, Slot};
use crate::plan::{PlannedTask, ShardRef};
use crate::pool::{Fleet, Pool};
use crate::prepared::Prepared;
use crate::routing::{Class, UnitIndex};
use crate::rules::{Answers, Facts, TaskIx};
use crate::shard::{Draft, Position, Renderer, Shard};
use crate::task::TaskKey;
use crate::time::Milliseconds;
use crate::units::UnitData;

/// Each planned task's unit and shard.
type TaskPlaces = BTreeMap<TaskKey, (UnitIndex, ShardRef)>;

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
        let drafts = Self::deal(prepared, &units, &placement, &runners);
        let shards = Self::render(prepared, &units, drafts)?;
        let spots = Self::lookup(&shards, &units);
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

    /// What a unit asks of a runner.
    fn demand(prepared: &Prepared<'_>, unit: &UnitData) -> Demand {
        let setups = prepared.request.capabilities.setups();
        let needed = setups.filter(|(name, _)| unit.unit.setup.contains(*name));
        let setup = needed
            .map(|(name, seconds)| (name.clone(), Milliseconds::from(seconds)))
            .collect();
        Demand {
            duration: unit.unit.duration,
            setup,
        }
    }

    /// Deals every class's units onto its runners, dropping empty runners.
    fn deal<'p>(
        prepared: &'p Prepared<'_>,
        units: &[UnitData],
        placement: &Placement,
        placed: &PlacedRunners,
    ) -> Vec<Draft<'p>> {
        let classes = placement.classes.iter().zip(&placed.runners);
        let mut drafts = Vec::new();
        for (class, runners) in classes {
            let pools = &prepared.request.pools;
            let runners = runners
                .iter()
                .filter_map(|at| Some((at.0, pools.get(at.0)?)));
            let runners: Vec<(usize, &Pool)> = runners.collect();
            let demands = class.units.iter().filter_map(|at| units.get(at.0));
            let lane = |(_, pool): &(usize, &Pool)| Lane {
                speed: pool.shard.speed,
                concurrency: pool.shard.concurrency,
            };
            let packing = Packing {
                demands: demands
                    .map(|unit| Self::demand(prepared, unit))
                    .collect(),
                lanes: runners.iter().map(lane).collect(),
            };
            let dealt = runners.into_iter().zip(packing.pack());
            for ((at, pool), nths) in dealt {
                let units =
                    nths.iter().filter_map(|nth| class.units.get(nth.0));
                let units: Vec<usize> = units.map(|unit| unit.0).collect();
                if !units.is_empty() {
                    drafts.push(Draft { at, pool, units });
                }
            }
        }
        drafts
    }

    /// Orders drafts within their groups, numbers them and renders them.
    fn render(
        prepared: &Prepared<'_>,
        units: &[UnitData],
        drafts: Vec<Draft<'_>>,
    ) -> Result<Vec<Shard>, PlanError> {
        let mut by_group: BTreeMap<&JobGroup, Vec<Draft<'_>>> = BTreeMap::new();
        for draft in drafts {
            by_group.entry(&draft.pool.group).or_default().push(draft);
        }
        let renderer = Renderer { prepared, units };
        let mut shards = Vec::new();
        for group in prepared.groups() {
            let mut drafts = by_group.remove(&group).unwrap_or_default();
            drafts.sort_by(|a, b| a.precedes(b, units));
            let total = drafts.len();
            for (nth, draft) in drafts.iter().enumerate() {
                let index = u16::try_from(nth.saturating_add(1));
                let position = Position {
                    index: index.unwrap_or(u16::MAX),
                    total,
                };
                shards.push(renderer.render(&group, position, draft)?);
            }
        }
        Ok(shards)
    }

    /// Maps each planned task to its unit and shard.
    fn lookup(shards: &[Shard], units: &[UnitData]) -> TaskPlaces {
        let mut refs = BTreeMap::new();
        for shard in shards {
            let group = shard.entry.group.clone();
            let place = ShardRef {
                group,
                index: shard.entry.index,
            };
            for at in &shard.units {
                let tasks =
                    units.get(at.0).into_iter().flat_map(|u| &u.unit.tasks);
                for task in tasks {
                    refs.insert(task.clone(), (*at, place.clone()));
                }
            }
        }
        refs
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
        let (unit, shard) = places.get(node.id)?;
        Some(PlannedTask {
            id: node.id.clone(),
            hash: node.task.hash.clone(),
            hash_reason: node.task.hash_reason.clone(),
            cache: node.standing,
            tags: node.task.all_tags().cloned().collect(),
            needs: needs.collect(),
            weight: node.weight.clone(),
            unit: *unit,
            shard: shard.clone(),
        })
    }
}

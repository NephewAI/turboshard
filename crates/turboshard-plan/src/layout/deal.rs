//! Dealing each class's units onto its runners.

use crate::pack::{RunnerLane, UnitDemand, UnitPacking};
use crate::placement::{PlacedRunners, RunnerPlacement};
use crate::prepared::PreparedRequest;
use crate::routing::{PoolIndex, RoutingClass};
use crate::shard::ShardDraft;
use crate::time::DurationMillis;
use crate::units::ShardUnit;

/// Deals the units of every class onto the runners placed for it.
pub(super) struct UnitDealer<'p, 'a> {
    /// The prepared request.
    pub(super) prepared: &'p PreparedRequest<'a>,
    /// The plan's units.
    pub(super) units: &'p [ShardUnit],
}

impl<'p, 'a> UnitDealer<'p, 'a> {
    /// A dealer over the plan's units.
    pub(super) fn new(
        prepared: &'p PreparedRequest<'a>,
        units: &'p [ShardUnit],
    ) -> Self {
        Self { prepared, units }
    }

    /// Deals every class's units onto its runners, dropping empty runners.
    pub(super) fn deal_classes(
        &self,
        placement: &RunnerPlacement,
        placed: &PlacedRunners,
    ) -> Vec<ShardDraft<'p>> {
        let classes = placement.classes.iter().zip(&placed.runners);
        classes
            .flat_map(|(class, runners)| self.deal_class(class, runners))
            .collect()
    }

    /// Deals one class's units onto its runners.
    fn deal_class(
        &self,
        class: &RoutingClass,
        runners: &[PoolIndex],
    ) -> Vec<ShardDraft<'p>> {
        let pools = &self.prepared.request.pools;
        let drafts = runners.iter().filter_map(|at| {
            let pool = pools.get(at.0)?;
            let units = Vec::new();
            Some(ShardDraft {
                at: at.0,
                pool,
                units,
            })
        });
        let drafts: Vec<ShardDraft<'p>> = drafts.collect();
        let demands = class.units.iter().filter_map(|at| self.units.get(at.0));
        let lane = |draft: &ShardDraft<'_>| RunnerLane {
            speed: draft.pool.shard.speed,
            concurrency: draft.pool.shard.concurrency,
        };
        let packing = UnitPacking {
            demands: demands.map(|unit| self.unit_demand(unit)).collect(),
            lanes: drafts.iter().map(lane).collect(),
        };
        let dealt = drafts.into_iter().zip(packing.pack_units());
        dealt
            .filter_map(|(draft, nths)| {
                let units =
                    nths.iter().filter_map(|nth| class.units.get(nth.0));
                let units: Vec<usize> = units.map(|unit| unit.0).collect();
                (!units.is_empty()).then_some(ShardDraft { units, ..draft })
            })
            .collect()
    }

    /// What a unit asks of a runner.
    fn unit_demand(&self, unit: &ShardUnit) -> UnitDemand {
        let setups = self.prepared.request.capabilities.setup_capabilities();
        let needed = setups.filter(|(name, _)| unit.setup.contains(*name));
        let setup = needed
            .map(|(name, seconds)| {
                (name.clone(), DurationMillis::from(seconds))
            })
            .collect();
        UnitDemand {
            duration: unit.duration,
            setup,
        }
    }
}

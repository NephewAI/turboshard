//! Dealing each class's units onto its runners.

use crate::pack::{Demand, Lane, Packing};
use crate::placement::{PlacedRunners, Placement};
use crate::prepared::Prepared;
use crate::routing::{Class, PoolIndex};
use crate::shard::Draft;
use crate::time::Milliseconds;
use crate::units::UnitData;

/// Deals the units of every class onto the runners placed for it.
pub(super) struct Dealer<'p, 'a> {
    /// The prepared request.
    pub(super) prepared: &'p Prepared<'a>,
    /// The plan's units.
    pub(super) units: &'p [UnitData],
}

impl<'p, 'a> Dealer<'p, 'a> {
    /// A dealer over the plan's units.
    pub(super) fn new(
        prepared: &'p Prepared<'a>,
        units: &'p [UnitData],
    ) -> Self {
        Self { prepared, units }
    }

    /// Deals every class's units onto its runners, dropping empty runners.
    pub(super) fn deal(
        &self,
        placement: &Placement,
        placed: &PlacedRunners,
    ) -> Vec<Draft<'p>> {
        let classes = placement.classes.iter().zip(&placed.runners);
        classes
            .flat_map(|(class, runners)| self.class(class, runners))
            .collect()
    }

    /// Deals one class's units onto its runners.
    fn class(&self, class: &Class, runners: &[PoolIndex]) -> Vec<Draft<'p>> {
        let pools = &self.prepared.request.pools;
        let drafts = runners.iter().filter_map(|at| {
            let pool = pools.get(at.0)?;
            let units = Vec::new();
            Some(Draft {
                at: at.0,
                pool,
                units,
            })
        });
        let drafts: Vec<Draft<'p>> = drafts.collect();
        let demands = class.units.iter().filter_map(|at| self.units.get(at.0));
        let lane = |draft: &Draft<'_>| Lane {
            speed: draft.pool.shard.speed,
            concurrency: draft.pool.shard.concurrency,
        };
        let packing = Packing {
            demands: demands.map(|unit| self.demand(unit)).collect(),
            lanes: drafts.iter().map(lane).collect(),
        };
        let dealt = drafts.into_iter().zip(packing.pack());
        dealt
            .filter_map(|(draft, nths)| {
                let units =
                    nths.iter().filter_map(|nth| class.units.get(nth.0));
                let units: Vec<usize> = units.map(|unit| unit.0).collect();
                (!units.is_empty()).then_some(Draft { units, ..draft })
            })
            .collect()
    }

    /// What a unit asks of a runner.
    fn demand(&self, unit: &UnitData) -> Demand {
        let setups = self.prepared.request.capabilities.setups();
        let needed = setups.filter(|(name, _)| unit.unit.setup.contains(*name));
        let setup = needed
            .map(|(name, seconds)| (name.clone(), Milliseconds::from(seconds)))
            .collect();
        Demand {
            duration: unit.unit.duration,
            setup,
        }
    }
}

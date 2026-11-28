//! Packing helpers: plain runners and the load of a runner.

use std::collections::BTreeMap;

use crate::pack::{Demand, Lane, Packing};
use crate::profile::{Concurrency, Speed};
use crate::routing::UnitIndex;
use crate::time::Milliseconds;

/// The lanes of a plain pool: one task at a time, at normal speed.
pub(super) const PLAIN: Lane = Lane {
    speed: Speed::ONE,
    concurrency: Concurrency::ONE,
};

impl Packing {
    /// Units with no setup, on `lanes` plain runners.
    pub(super) fn plain(weights: &[Milliseconds], lanes: usize) -> Self {
        let demand = |duration: &Milliseconds| Demand {
            duration: *duration,
            setup: BTreeMap::new(),
        };
        Self {
            demands: weights.iter().map(demand).collect(),
            lanes: vec![PLAIN; lanes],
        }
    }

    /// The total time of the units on a runner.
    pub(super) fn load(&self, units: &[UnitIndex]) -> u64 {
        units
            .iter()
            .filter_map(|at| self.demands.get(at.0))
            .map(|demand| demand.duration.0)
            .sum()
    }
}

//! Packing helpers: plain runners and the load of a runner.

use std::collections::BTreeMap;

use crate::pack::{RunnerLane, UnitDemand, UnitPacking};
use crate::profile::{RunnerSpeed, TaskConcurrency};
use crate::routing::UnitIndex;
use crate::time::DurationMillis;

/// The lanes of a plain pool: one task at a time, at normal speed.
pub(super) const PLAIN: RunnerLane = RunnerLane {
    speed: RunnerSpeed::ONE,
    concurrency: TaskConcurrency::ONE,
};

impl UnitPacking {
    /// Units with no setup, on `lanes` plain runners.
    pub(super) fn plain_packing(
        weights: &[DurationMillis],
        lanes: usize,
    ) -> Self {
        let demand = |duration: &DurationMillis| UnitDemand {
            duration: *duration,
            setup: BTreeMap::new(),
        };
        Self {
            demands: weights.iter().map(demand).collect(),
            lanes: vec![PLAIN; lanes],
        }
    }

    /// The total time of the units on a runner.
    pub(super) fn lane_load(&self, units: &[UnitIndex]) -> u64 {
        units
            .iter()
            .filter_map(|at| self.demands.get(at.0))
            .map(|demand| demand.duration.0)
            .sum()
    }
}

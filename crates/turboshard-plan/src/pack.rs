//! Packing: each unit, heaviest first, onto the runner that finishes first.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use crate::names::CapName;
use crate::profile::{RunnerSpeed, TaskConcurrency};
use crate::routing::UnitIndex;
use crate::time::DurationMillis;

/// What a unit asks of a runner: its time, and the setups it needs.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct UnitDemand {
    /// The unit's planned time, missed prerequisites included.
    pub duration: DurationMillis,
    /// Each setup capability it needs, with the time to set it up.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub setup: BTreeMap<CapName, DurationMillis>,
}

/// One runner to fill: how fast it works through tasks.
#[derive(Debug, Clone, Copy, PartialEq, TypeGenerator)]
pub struct RunnerLane {
    /// The pool's relative speed.
    pub speed: RunnerSpeed,
    /// Tasks the runner runs at once.
    pub concurrency: TaskConcurrency,
}

/// Units to deal onto runners.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct UnitPacking {
    /// The units, by position.
    #[generator(produce::<Vec<_>>().with().len(0usize..=12))]
    pub demands: Vec<UnitDemand>,
    /// The runners.
    #[generator(produce::<Vec<_>>().with().len(1usize..=5))]
    pub lanes: Vec<RunnerLane>,
}

/// A runner while it is being filled.
struct FilledRunner {
    /// The runner's speed and concurrency.
    lane: RunnerLane,
    /// Units placed so far.
    units: Vec<UnitIndex>,
    /// Their task time.
    load: DurationMillis,
    /// Setups already paid for.
    setup: BTreeSet<CapName>,
    /// Time spent on those setups.
    setup_time: DurationMillis,
}

impl FilledRunner {
    /// A runner with nothing on it.
    fn from_lane(lane: RunnerLane) -> Self {
        Self {
            lane,
            units: Vec::new(),
            load: DurationMillis(0),
            setup: BTreeSet::new(),
            setup_time: DurationMillis(0),
        }
    }

    /// Setups the demand needs that this runner lacks yet, and their time.
    fn extra_setup_time(&self, demand: &UnitDemand) -> DurationMillis {
        let unpaid = demand
            .setup
            .iter()
            .filter(|(cap, _)| !self.setup.contains(*cap));
        unpaid.map(|(_, time)| *time).sum()
    }

    /// When the runner would finish if it took the demand too, in milliseconds.
    fn finish_with(&self, demand: &UnitDemand) -> f64 {
        let rate = self.lane.speed.as_factor()
            * f64::from(self.lane.concurrency.as_number().get());
        let work = self.load.saturating_plus(demand.duration).to_f64() / rate;
        self.setup_time
            .saturating_plus(self.extra_setup_time(demand))
            .to_f64()
            + work
    }

    /// Puts the unit on the runner.
    fn push_unit(&mut self, at: UnitIndex, demand: &UnitDemand) {
        self.setup_time = self
            .setup_time
            .saturating_plus(self.extra_setup_time(demand));
        self.setup.extend(demand.setup.keys().cloned());
        self.load = self.load.saturating_plus(demand.duration);
        self.units.push(at);
    }
}

impl UnitPacking {
    /// Deals units heaviest first, each to the runner finishing earliest.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::*;
    /// let demand = |ms| UnitDemand {
    ///     duration: DurationMillis(ms),
    ///     setup: Default::default(),
    /// };
    /// let lane = RunnerLane {
    ///     speed: RunnerSpeed::ONE,
    ///     concurrency: TaskConcurrency::ONE,
    /// };
    /// let packing = UnitPacking {
    ///     demands: vec![demand(5), demand(4), demand(3)],
    ///     lanes: vec![lane, lane],
    /// };
    /// let want = [vec![UnitIndex(0)], vec![UnitIndex(1), UnitIndex(2)]];
    /// assert_eq!(packing.pack_units(), want);
    /// ```
    #[must_use]
    pub fn pack_units(&self) -> Vec<Vec<UnitIndex>> {
        let mut order: Vec<(usize, &UnitDemand)> =
            self.demands.iter().enumerate().collect();
        order.sort_by_key(|(at, demand)| {
            (std::cmp::Reverse(demand.duration), *at)
        });
        let lanes = self.lanes.iter().copied().map(FilledRunner::from_lane);
        let filled = order.into_iter().fold(
            lanes.collect::<Vec<_>>(),
            |mut lanes, (at, demand)| {
                let best = lanes
                    .iter_mut()
                    .map(|lane| (lane.finish_with(demand), lane))
                    .min_by(|(a, _), (b, _)| a.total_cmp(b));
                if let Some((_, lane)) = best {
                    lane.push_unit(UnitIndex(at), demand);
                }
                lanes
            },
        );
        filled.into_iter().map(|lane| lane.units).collect()
    }
}

#[cfg(test)]
mod tests;

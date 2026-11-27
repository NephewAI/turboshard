//! Packing: each unit, heaviest first, onto the runner that finishes first.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use crate::names::CapName;
use crate::profile::{Concurrency, Speed};
use crate::routing::UnitIndex;
use crate::time::Milliseconds;

/// What a unit asks of a runner: its time, and the setups it needs.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Demand {
    /// The unit's planned time, missed prerequisites included.
    pub duration: Milliseconds,
    /// Each setup capability it needs, with the time to set it up.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub setup: BTreeMap<CapName, Milliseconds>,
}

/// One runner to fill: how fast it works through tasks.
#[derive(Debug, Clone, Copy, PartialEq, TypeGenerator)]
pub struct Lane {
    /// The pool's relative speed.
    pub speed: Speed,
    /// Tasks the runner runs at once.
    pub concurrency: Concurrency,
}

/// Units to deal onto runners.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct Packing {
    /// The units, by position.
    #[generator(produce::<Vec<_>>().with().len(0usize..=12))]
    pub demands: Vec<Demand>,
    /// The runners.
    #[generator(produce::<Vec<_>>().with().len(1usize..=5))]
    pub lanes: Vec<Lane>,
}

/// A runner while it is being filled.
struct Filling {
    /// The runner's speed and concurrency.
    lane: Lane,
    /// Units placed so far.
    units: Vec<UnitIndex>,
    /// Their task time.
    load: Milliseconds,
    /// Setups already paid for.
    setup: BTreeSet<CapName>,
    /// Time spent on those setups.
    setup_time: Milliseconds,
}

impl Filling {
    /// A runner with nothing on it.
    fn empty(lane: Lane) -> Self {
        Self {
            lane,
            units: Vec::new(),
            load: Milliseconds(0),
            setup: BTreeSet::new(),
            setup_time: Milliseconds(0),
        }
    }

    /// Setups the demand needs that this runner lacks yet, and their time.
    fn new_setup(&self, demand: &Demand) -> Milliseconds {
        let unpaid = demand
            .setup
            .iter()
            .filter(|(cap, _)| !self.setup.contains(*cap));
        unpaid.map(|(_, time)| *time).sum()
    }

    /// When the runner would finish if it took the demand too, in milliseconds.
    fn finish_with(&self, demand: &Demand) -> f64 {
        let rate =
            self.lane.speed.0 * f64::from(self.lane.concurrency.0.max(1));
        let work = self.load.plus(demand.duration).to_f64() / rate;
        self.setup_time.plus(self.new_setup(demand)).to_f64() + work
    }

    /// Puts the unit on the runner.
    fn push(&mut self, at: UnitIndex, demand: &Demand) {
        self.setup_time = self.setup_time.plus(self.new_setup(demand));
        self.setup.extend(demand.setup.keys().cloned());
        self.load = self.load.plus(demand.duration);
        self.units.push(at);
    }
}

impl Packing {
    /// Deals units heaviest first, each to the runner finishing earliest.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Concurrency, Demand, Lane, Milliseconds};
    /// use turboshard_plan::{Packing, Speed, UnitIndex};
    ///
    /// let demand = |ms| Demand {
    ///     duration: Milliseconds(ms),
    ///     setup: Default::default(),
    /// };|ms| Demand { duration: Milliseconds(ms), setup: Default::default() };
    /// let lane = Lane { speed: Speed(1.0), concurrency: Concurrency(1) };
    /// let packing = Packing {
    ///     demands: vec![demand(5), demand(4), demand(3)],
    ///     lanes: vec![lane, lane],
    /// };
    /// let packed = packing.pack();
    /// let want = [vec![UnitIndex(0)], vec![UnitIndex(1), UnitIndex(2)]];
    /// assert_eq!(packed, want);
    /// ```
    #[must_use]
    pub fn pack(&self) -> Vec<Vec<UnitIndex>> {
        let mut order: Vec<(usize, &Demand)> =
            self.demands.iter().enumerate().collect();
        order.sort_by_key(|(at, demand)| {
            (std::cmp::Reverse(demand.duration), *at)
        });
        let mut lanes: Vec<Filling> =
            self.lanes.iter().copied().map(Filling::empty).collect();
        for (at, demand) in order {
            let best = lanes
                .iter_mut()
                .enumerate()
                .min_by(|(i, a), (j, b)| {
                    a.finish_with(demand)
                        .total_cmp(&b.finish_with(demand))
                        .then(i.cmp(j))
                })
                .map(|(_, lane)| lane);
            if let Some(lane) = best {
                lane.push(UnitIndex(at), demand);
            }
        }
        lanes.into_iter().map(|lane| lane.units).collect()
    }
}

#[cfg(test)]
mod tests;

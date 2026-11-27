//! Properties of packing.

use bolero::check;

use super::*;

/// The lanes of a plain pool: one task at a time, at normal speed.
const PLAIN: Lane = Lane {
    speed: Speed(1.0),
    concurrency: Concurrency(1),
};

/// Units with no setup, on `lanes` plain runners.
impl Packing {
    fn plain(weights: &[Milliseconds], lanes: usize) -> Self {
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
    fn load(&self, units: &[UnitIndex]) -> u64 {
        units
            .iter()
            .filter_map(|at| self.demands.get(at.0))
            .map(|demand| demand.duration.0)
            .sum()
    }
}

#[test]
fn packing_places_every_unit_once() {
    check!().with_type::<Packing>().for_each(|packing| {
        let packed = packing.pack();
        assert_eq!(packed.len(), packing.lanes.len());
        let mut placed: Vec<UnitIndex> = packed.concat();
        placed.sort_unstable();
        let every: Vec<UnitIndex> =
            (0..packing.demands.len()).map(UnitIndex).collect();
        assert_eq!(placed, every);
    });
}

#[test]
fn equal_runners_leave_none_empty_while_there_are_units_to_go_round() {
    check!().with_type::<(Vec<Milliseconds>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            if weights.iter().any(|weight| weight.0 == 0) {
                return;
            }
            let packed = Packing::plain(weights, lanes).pack();
            let busy = packed.iter().filter(|units| !units.is_empty()).count();
            assert_eq!(busy, lanes.min(weights.len()));
        },
    );
}

#[test]
fn every_shard_fits_under_the_average_once_its_smallest_unit_is_set_aside() {
    check!().with_type::<(Vec<Milliseconds>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            let packing = Packing::plain(weights, lanes);
            let count = u64::try_from(lanes).unwrap_or(u64::MAX);
            let total: u64 = weights.iter().map(|weight| weight.0).sum();
            for units in packing.pack() {
                let smallest = units
                    .iter()
                    .filter_map(|at| weights.get(at.0))
                    .map(|weight| weight.0)
                    .min();
                let spread = smallest
                    .unwrap_or(0)
                    .saturating_mul(count.saturating_sub(1));
                let load = packing.load(&units).saturating_mul(count);
                assert!(load <= total.saturating_add(spread));
            }
        },
    );
}

#[test]
fn each_unit_goes_to_the_runner_where_it_finishes_earliest() {
    check!().with_type::<Packing>().for_each(|packing| {
        let mut order: Vec<usize> = (0..packing.demands.len()).collect();
        order.sort_by_key(|at| {
            (
                std::cmp::Reverse(
                    packing.demands.get(*at).map(|demand| demand.duration),
                ),
                *at,
            )
        });
        let packed = packing.pack();
        let mut lanes: Vec<Filling> =
            packing.lanes.iter().copied().map(Filling::empty).collect();
        for at in order {
            let Some(demand) = packing.demands.get(at) else {
                continue;
            };
            let chosen = packed
                .iter()
                .position(|units| units.contains(&UnitIndex(at)));
            let finishes: Vec<f64> =
                lanes.iter().map(|lane| lane.finish_with(demand)).collect();
            let best = finishes.iter().copied().min_by(f64::total_cmp);
            let own = chosen.and_then(|lane| finishes.get(lane)).copied();
            assert_eq!(own.map(f64::to_bits), best.map(f64::to_bits));
            if let Some(lane) = chosen.and_then(|lane| lanes.get_mut(lane)) {
                lane.push(UnitIndex(at), demand);
            }
        }
    });
}

#[test]
fn the_heaviest_unit_is_placed_first_and_ties_go_to_the_first_unit() {
    check!().with_type::<(Vec<Milliseconds>, u8)>().for_each(
        |(weights, lanes)| {
            let lanes = usize::from(*lanes % 8) + 1;
            let packed = Packing::plain(weights, lanes).pack();
            let heaviest = weights
                .iter()
                .enumerate()
                .max_by_key(|(at, weight)| (weight.0, std::cmp::Reverse(*at)))
                .map(|(at, _)| UnitIndex(at));
            let first = packed.first().and_then(|units| units.first()).copied();
            assert_eq!(first, heaviest);
        },
    );
}

#[test]
fn a_faster_runner_takes_more_work() {
    check!().with_type::<(Vec<Milliseconds>, Speed)>().for_each(
        |(weights, speed)| {
            let fast = Lane {
                speed: Speed(speed.0 + 1.0),
                ..PLAIN
            };
            let mut packing = Packing::plain(weights, 2);
            packing.lanes = vec![PLAIN, fast];
            let loads: Vec<u64> = packing
                .pack()
                .iter()
                .map(|units| packing.load(units))
                .collect();
            let heaviest = weights.iter().map(|weight| weight.0).max();
            if let (Some(slow), Some(fast)) = (loads.first(), loads.get(1)) {
                assert!(*slow <= fast.saturating_add(heaviest.unwrap_or(0)));
            }
        },
    );
}

#[test]
fn a_runner_that_paid_for_a_setup_takes_the_next_unit_that_needs_it() {
    check!()
        .with_type::<(Milliseconds, Milliseconds, CapName)>()
        .for_each(|(duration, setup, cap)| {
            let other = CapName::from("other");
            let needing = |cap: &CapName| Demand {
                duration: *duration,
                setup: BTreeMap::from([(cap.clone(), *setup)]),
            };
            let packing = Packing {
                demands: vec![needing(cap), needing(&other), needing(&other)],
                lanes: vec![PLAIN, PLAIN],
            };
            let together =
                vec![vec![UnitIndex(0)], vec![UnitIndex(1), UnitIndex(2)]];
            assert_eq!(packing.pack() == together, setup.0 > 0);
        });
}

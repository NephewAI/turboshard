//! Properties of where packing puts each unit.

use bolero::check;

use super::support::PLAIN;
use crate::names::CapName;
use crate::pack::{Demand, Filling, Lane, Packing};
use crate::profile::Speed;
use crate::routing::UnitIndex;
use crate::time::Milliseconds;
use std::collections::BTreeMap;

#[test]
fn each_unit_goes_to_the_runner_where_it_finishes_earliest() {
    check!().with_type::<Packing>().for_each(|packing| {
        let mut order: Vec<(usize, &Demand)> =
            packing.demands.iter().enumerate().collect();
        order.sort_by_key(|(at, demand)| {
            (std::cmp::Reverse(demand.duration), *at)
        });
        let packed = packing.pack();
        let lanes = packing.lanes.iter().copied().map(Filling::empty);
        let filled = order.into_iter().fold(
            lanes.collect::<Vec<_>>(),
            |mut lanes, (at, demand)| {
                let chosen = packed
                    .iter()
                    .position(|units| units.contains(&UnitIndex(at)));
                let finishes: Vec<f64> =
                    lanes.iter().map(|lane| lane.finish_with(demand)).collect();
                let best = finishes.iter().copied().min_by(f64::total_cmp);
                let own = chosen.and_then(|lane| finishes.get(lane)).copied();
                assert_eq!(own.map(f64::to_bits), best.map(f64::to_bits));
                if let Some(lane) = chosen.and_then(|lane| lanes.get_mut(lane))
                {
                    lane.push(UnitIndex(at), demand);
                }
                lanes
            },
        );
        assert_eq!(filled.len(), packing.lanes.len());
    });
}

#[test]
fn a_faster_runner_takes_more_work() {
    check!().with_type::<(Vec<Milliseconds>, Speed)>().for_each(
        |(weights, speed)| {
            let Ok(faster) = Speed::try_from(f64::from(*speed) + 1.0) else {
                return;
            };
            let fast = Lane {
                speed: faster,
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

#[test]
fn a_lone_unit_goes_to_the_runner_that_works_through_tasks_faster() {
    check!().with_type::<(Milliseconds, Lane, Lane)>().for_each(
        |(duration, first, second)| {
            if duration.0 == 0 {
                return;
            }
            let rate = |lane: &Lane| {
                f64::from(lane.speed) * f64::from(lane.concurrency.get().get())
            };
            let packing = Packing {
                demands: vec![Demand {
                    duration: *duration,
                    setup: BTreeMap::new(),
                }],
                lanes: vec![*first, *second],
            };
            let lane = usize::from(rate(first) < rate(second));
            let want: Vec<Vec<UnitIndex>> = (0..2)
                .map(|at| {
                    if at == lane {
                        vec![UnitIndex(0)]
                    } else {
                        Vec::new()
                    }
                })
                .collect();
            assert_eq!(packing.pack(), want);
        },
    );
}

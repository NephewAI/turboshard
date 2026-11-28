//! Properties of where packing puts each unit.

use bolero::check;

use super::support::PLAIN;
use crate::names::CapName;
use crate::pack::{FilledRunner, RunnerLane, UnitDemand, UnitPacking};
use crate::profile::RunnerSpeed;
use crate::routing::UnitIndex;
use crate::time::DurationMillis;
use std::collections::BTreeMap;

#[test]
fn each_unit_goes_to_the_runner_where_it_finishes_earliest() {
    check!().with_type::<UnitPacking>().for_each(|packing| {
        let mut order: Vec<(usize, &UnitDemand)> =
            packing.demands.iter().enumerate().collect();
        order.sort_by_key(|(at, demand)| {
            (std::cmp::Reverse(demand.duration), *at)
        });
        let packed = packing.pack_units();
        let lanes = packing.lanes.iter().copied().map(FilledRunner::from_lane);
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
                    lane.push_unit(UnitIndex(at), demand);
                }
                lanes
            },
        );
        assert_eq!(filled.len(), packing.lanes.len());
    });
}

#[test]
fn a_faster_runner_takes_more_work() {
    check!()
        .with_type::<(Vec<DurationMillis>, RunnerSpeed)>()
        .for_each(|(weights, speed)| {
            let Ok(faster) = RunnerSpeed::try_from(f64::from(*speed) + 1.0)
            else {
                return;
            };
            let fast = RunnerLane {
                speed: faster,
                ..PLAIN
            };
            let mut packing = UnitPacking::plain_packing(weights, 2);
            packing.lanes = vec![PLAIN, fast];
            let loads: Vec<u64> = packing
                .pack_units()
                .iter()
                .map(|units| packing.lane_load(units))
                .collect();
            let heaviest = weights.iter().map(|weight| weight.0).max();
            if let (Some(slow), Some(fast)) = (loads.first(), loads.get(1)) {
                assert!(*slow <= fast.saturating_add(heaviest.unwrap_or(0)));
            }
        });
}

#[test]
fn a_runner_that_paid_for_a_setup_takes_the_next_unit_that_needs_it() {
    check!()
        .with_type::<(DurationMillis, DurationMillis, CapName)>()
        .for_each(|(duration, setup, cap)| {
            let other = CapName::from("other");
            let needing = |cap: &CapName| UnitDemand {
                duration: *duration,
                setup: BTreeMap::from([(cap.clone(), *setup)]),
            };
            let packing = UnitPacking {
                demands: vec![needing(cap), needing(&other), needing(&other)],
                lanes: vec![PLAIN, PLAIN],
            };
            let together =
                vec![vec![UnitIndex(0)], vec![UnitIndex(1), UnitIndex(2)]];
            assert_eq!(packing.pack_units() == together, setup.0 > 0);
        });
}

#[test]
fn a_lone_unit_goes_to_the_runner_that_works_through_tasks_faster() {
    check!()
        .with_type::<(DurationMillis, RunnerLane, RunnerLane)>()
        .for_each(|(duration, first, second)| {
            if duration.0 == 0 {
                return;
            }
            let rate = |lane: &RunnerLane| {
                f64::from(lane.speed)
                    * f64::from(lane.concurrency.as_number().get())
            };
            let packing = UnitPacking {
                demands: vec![UnitDemand {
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
            assert_eq!(packing.pack_units(), want);
        });
}

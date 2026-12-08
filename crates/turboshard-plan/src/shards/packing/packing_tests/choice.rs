//! Property tests for where packing puts each unit.

use std::time::Duration;

use bolero::check;

use super::helpers::packing_units::{
    PLAIN, RunnerLane, build_demanding_units, fill_plain, pools_of,
    timed_units, to_millis,
};
use crate::names::CapName;
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::runners::pool::RunnerPool;
use crate::shards::unit::ShardUnit;

/// A unit's time, and whether it needs the one setup.
type TaskDemand = (u16, bool);

#[test]
fn each_unit_goes_to_the_runner_where_it_finishes_earliest() {
    check!()
        .with_type::<(Vec<TaskDemand>, Vec<RunnerLane>, RunnerPool)>()
        .for_each(|(demands, lanes, pool)| {
            let (caps, units) = build_demanding_units(demands);
            let pools = pools_of(pool, lanes);
            let chosen = fill_plain(&units, &pools, &caps);
            let mut order: Vec<_> = units.iter().enumerate().collect();
            order.sort_by_key(|(at, u)| (std::cmp::Reverse(u.duration), *at));
            let fresh = fill_plain(&[], &pools, &caps);
            order.into_iter().fold(fresh, |mut fresh, (at, unit)| {
                let ends: Vec<f64> = fresh
                    .iter()
                    .map(|d| d.estimate_finish_time(unit, &caps))
                    .collect();
                let best = ends.iter().copied().min_by(f64::total_cmp);
                let lane = chosen.iter().position(|d| d.units.contains(&at));
                let own = lane.and_then(|lane| ends.get(lane)).copied();
                assert_eq!(own.map(f64::to_bits), best.map(f64::to_bits));
                if let Some(draft) = lane.and_then(|lane| fresh.get_mut(lane)) {
                    draft.take_unit(at, unit, &caps);
                }
                fresh
            });
        });
}

#[test]
fn a_runner_that_paid_for_a_setup_takes_the_next_unit_that_needs_it() {
    check!()
        .with_type::<(u16, u16, CapName, RunnerPool)>()
        .for_each(|(duration, setup, cap, pool)| {
            let other = CapName::from("other");
            let kind =
                CapabilityKind::Setup(Duration::from_secs(u64::from(*setup)));
            let defined = [(cap.clone(), kind), (other.clone(), kind)];
            let caps = CapabilitySet {
                defined: defined.into(),
            };
            let needing = |cap: &CapName| {
                ShardUnit::from_duration_and_setups(
                    to_millis(*duration),
                    std::slice::from_ref(cap),
                )
            };
            let units = [needing(cap), needing(&other), needing(&other)];
            let bare = RunnerPool {
                has: Vec::new(),
                ..pool.clone()
            };
            let pools = pools_of(&bare, &[PLAIN, PLAIN]);
            let drafts = fill_plain(&units, &pools, &caps);
            let held: Vec<_> = drafts.iter().map(|d| d.units.clone()).collect();
            let together = vec![vec![0], vec![1, 2]];
            assert_eq!(held == together, *setup > 0 && cap != &other);
        });
}

#[test]
fn a_lone_unit_goes_to_the_runner_that_works_through_tasks_faster() {
    check!()
        .with_type::<(u16, RunnerLane, RunnerLane, RunnerPool)>()
        .for_each(|(duration, first, second, pool)| {
            let rate = |(speed, tasks): &RunnerLane| {
                f64::from(*speed) * f64::from(u8::from(*tasks))
            };
            let pools = pools_of(pool, &[*first, *second]);
            let units = timed_units(&[*duration]);
            let drafts = fill_plain(&units, &pools, &CapabilitySet::default());
            let faster = *duration > 0 && rate(first) < rate(second);
            let taking = drafts.iter().position(|d| !d.units.is_empty());
            assert_eq!(taking, Some(usize::from(faster)));
        });
}

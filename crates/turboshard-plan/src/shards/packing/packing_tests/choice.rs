//! Property tests for where packing puts each unit.

use bolero::check;

use super::helpers::packing_units::{
    build_demanding_units, fill_plain, pools_of, timed_units,
};
use crate::runners::capabilities::CapabilitySet;
use crate::runners::pool::RunnerPool;
use crate::runners::profile::TaskConcurrency;

/// A unit's time, and whether it needs the one setup.
type TaskDemand = (u16, bool);

#[test]
fn each_unit_goes_to_the_runner_where_it_finishes_earliest() {
    check!()
        .with_type::<(Vec<TaskDemand>, Vec<TaskConcurrency>, RunnerPool)>()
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
                    draft.take_unit(at, unit);
                }
                fresh
            });
        });
}

#[test]
fn a_lone_unit_goes_to_the_runner_that_works_through_tasks_faster() {
    check!()
        .with_type::<(u16, TaskConcurrency, TaskConcurrency, RunnerPool)>()
        .for_each(|(duration, first, second, pool)| {
            let pools = pools_of(pool, &[*first, *second]);
            let units = timed_units(&[*duration]);
            let drafts = fill_plain(&units, &pools, &CapabilitySet::default());
            let faster = *duration > 0 && u8::from(*first) < u8::from(*second);
            let taking = drafts.iter().position(|d| !d.units.is_empty());
            assert_eq!(taking, Some(usize::from(faster)));
        });
}

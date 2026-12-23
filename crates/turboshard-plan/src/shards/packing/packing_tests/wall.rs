//! Property tests for time factors and the wall target in packing.

use std::time::Duration;

use bolero::check;

use super::helpers::packing_units::{
    PLAIN, fill_capped, fill_plain, pool_priced, pools_of, rate_of,
    timed_units, to_millis,
};
use crate::runners::capabilities::CapabilitySet;
use crate::runners::pool::RunnerPool;
use crate::runners::profile::{TaskConcurrency, TimeFactor};
use crate::shards::runner::ShardDraft;
use crate::shards::unit::ShardUnit;

/// The runners of a case: whether each is free, its time factor and its
/// concurrency.
type Lanes = Vec<(bool, TimeFactor, TaskConcurrency)>;

/// Builds the pools of the lanes from one pool.
fn build_lane_pools(pool: &RunnerPool, lanes: &Lanes) -> Vec<RunnerPool> {
    let each =
        |(free, factor, concurrency): &(bool, TimeFactor, TaskConcurrency)| {
            pool_priced(pool, *free, *factor, *concurrency)
        };
    lanes.iter().map(each).collect()
}

/// Returns when the draft finishes what it holds, in seconds.
fn finish_of(draft: &ShardDraft<'_>) -> f64 {
    let caps = CapabilitySet::default();
    draft.estimate_finish_time(&ShardUnit::default(), &caps)
}

/// Lists the positions of each draft's units.
fn list_placements(drafts: &[ShardDraft<'_>]) -> Vec<Vec<usize>> {
    drafts.iter().map(|draft| draft.units.clone()).collect()
}

#[test]
fn a_runners_estimate_is_its_work_over_its_throughput_times_the_time_factor() {
    check!()
        .with_type::<(u16, TimeFactor, TaskConcurrency, RunnerPool)>()
        .for_each(|(time, factor, concurrency, pool)| {
            let slow = pool_priced(pool, true, *factor, *concurrency);
            let neutral =
                pool_priced(pool, true, TimeFactor::default(), *concurrency);
            let unit =
                ShardUnit::from_duration_and_setups(to_millis(*time), &[]);
            let caps = CapabilitySet::default();
            let estimate = |pool: &RunnerPool| {
                ShardDraft::new(0, pool).estimate_finish_time(&unit, &caps)
            };
            let rate = rate_of(&neutral);
            let secs = unit.duration.as_secs_f64();
            assert_eq!(estimate(&neutral).to_bits(), (secs / rate).to_bits());
            let want = secs * f64::from(*factor) / rate;
            assert!((estimate(&slow) - want).abs() <= 1e-9);
        });
}

#[test]
fn without_a_target_cost_does_not_change_the_packing() {
    check!()
        .with_type::<(Vec<u16>, Lanes, RunnerPool)>()
        .for_each(|(times, lanes, pool)| {
            let units = timed_units(times);
            let caps = CapabilitySet::default();
            let as_is = build_lane_pools(pool, lanes);
            let free: Lanes =
                lanes.iter().map(|(_, f, c)| (true, *f, *c)).collect();
            let paid: Lanes =
                lanes.iter().map(|(_, f, c)| (false, *f, *c)).collect();
            let (free, paid) =
                (build_lane_pools(pool, &free), build_lane_pools(pool, &paid));
            let places = |pools: &[RunnerPool]| {
                list_placements(&fill_plain(&units, pools, &caps))
            };
            assert_eq!(places(&as_is), places(&free));
            assert_eq!(places(&as_is), places(&paid));
        });
}

#[test]
fn with_a_target_free_runners_finish_within_it_while_a_paid_runner_exists() {
    check!()
        .with_type::<(Vec<u16>, Lanes, u16, RunnerPool)>()
        .for_each(|(times, lanes, target, pool)| {
            let units = timed_units(times);
            let pools = build_lane_pools(pool, lanes);
            let wall = Duration::from_millis(u64::from(*target));
            let caps = CapabilitySet::default();
            let drafts = fill_capped(&units, &pools, &caps, Some(wall));
            let paid = lanes.iter().any(|(free, ..)| !free);
            let within = |draft: &ShardDraft<'_>| {
                !draft.pool.cost.is_free()
                    || finish_of(draft) <= wall.as_secs_f64()
            };
            assert!(!paid || drafts.iter().all(within));
            let mut placed: Vec<usize> =
                drafts.iter().flat_map(|d| d.units.clone()).collect();
            placed.sort_unstable();
            let all = (0..units.len()).collect::<Vec<_>>();
            assert!(pools.is_empty() || placed == all);
        });
}

#[test]
fn a_target_with_no_paid_runner_changes_nothing() {
    check!()
        .with_type::<(
            Vec<u16>,
            Vec<(TimeFactor, TaskConcurrency)>,
            u16,
            RunnerPool,
        )>()
        .for_each(|(times, lanes, target, pool)| {
            let units = timed_units(times);
            let lanes: Lanes =
                lanes.iter().map(|(f, c)| (true, *f, *c)).collect();
            let pools = build_lane_pools(pool, &lanes);
            let wall = Duration::from_millis(u64::from(*target));
            let caps = CapabilitySet::default();
            let capped = fill_capped(&units, &pools, &caps, Some(wall));
            let plain = fill_plain(&units, &pools, &caps);
            assert_eq!(list_placements(&capped), list_placements(&plain));
        });
}

/// A runner's position, its finish estimate and whether it is free.
type LaneEstimate = (usize, f64, bool);

/// Asserts that the unit went to the free runner it fills best within the wall,
/// or else to the paid runner that finishes it earliest.
fn assert_lane_choice(ends: &[f64], free: &[bool], wall: f64, lane: usize) {
    let lanes = ends.iter().zip(free).enumerate();
    let lanes: Vec<LaneEstimate> =
        lanes.map(|(at, (end, free))| (at, *end, *free)).collect();
    let fits = |(_, end, free): &&LaneEstimate| *free && *end <= wall;
    let paid = |(_, _, free): &&LaneEstimate| !*free;
    let fitting: Vec<_> = lanes.iter().filter(fits).collect();
    let paying: Vec<_> = lanes.iter().filter(paid).collect();
    let ends_of = |set: &[&LaneEstimate]| -> Vec<f64> {
        set.iter().map(|(_, end, _)| *end).collect()
    };
    let (set, best) = if fitting.is_empty() {
        let ends = ends_of(&paying);
        (&paying, ends.into_iter().min_by(f64::total_cmp))
    } else {
        let ends = ends_of(&fitting);
        (&fitting, ends.into_iter().max_by(f64::total_cmp))
    };
    let own = ends.get(lane).copied();
    assert!(paying.is_empty() || set.iter().any(|(at, ..)| *at == lane));
    assert!(
        paying.is_empty() || own.map(f64::to_bits) == best.map(f64::to_bits)
    );
}

#[test]
fn a_unit_goes_to_the_free_runner_it_fills_best_else_the_earliest_paid_one() {
    check!()
        .with_type::<(Vec<u16>, Lanes, u16, RunnerPool)>()
        .for_each(|(times, lanes, target, pool)| {
            let units = timed_units(times);
            let pools = build_lane_pools(pool, lanes);
            let wall = Duration::from_millis(u64::from(*target));
            let caps = CapabilitySet::default();
            let chosen = fill_capped(&units, &pools, &caps, Some(wall));
            let free: Vec<bool> =
                lanes.iter().map(|(free, ..)| *free).collect();
            let mut order: Vec<_> = units.iter().enumerate().collect();
            order.sort_by_key(|(at, u)| (std::cmp::Reverse(u.duration), *at));
            let fresh = fill_plain(&[], &pools, &caps);
            order.into_iter().fold(fresh, |mut fresh, (at, unit)| {
                let ends: Vec<f64> = fresh
                    .iter()
                    .map(|d| d.estimate_finish_time(unit, &caps))
                    .collect();
                let lane = chosen.iter().position(|d| d.units.contains(&at));
                let lane = lane.unwrap_or(0);
                assert_lane_choice(&ends, &free, wall.as_secs_f64(), lane);
                if let Some(draft) = fresh.get_mut(lane) {
                    draft.take_unit(at, unit);
                }
                fresh
            });
        });
}

#[test]
fn a_target_fills_the_first_free_runner_before_the_next() {
    check!()
        .with_type::<(u8, RunnerPool)>()
        .for_each(|(count, pool)| {
            let count = usize::from(*count % 12);
            let times = vec![10u16; count];
            let units = timed_units(&times);
            let mut lanes = pools_of(pool, &[PLAIN; 3]);
            lanes.iter_mut().take(2).for_each(|p| p.cost.0 = 0.0);
            lanes.iter_mut().skip(2).for_each(|p| p.cost.0 = 1.0);
            let wall = Duration::from_millis(30);
            let caps = CapabilitySet::default();
            let drafts = fill_capped(&units, &lanes, &caps, Some(wall));
            let held: Vec<usize> =
                drafts.iter().map(|d| d.units.len()).collect();
            let first = count.min(3);
            let second = count.saturating_sub(3).min(3);
            let paid = count.saturating_sub(6);
            assert_eq!(held, vec![first, second, paid]);
        });
}

#[test]
fn a_task_that_fills_the_memory_runs_alone_and_a_small_one_shares_the_runner() {
    check!()
        .with_type::<(u16, TimeFactor, TaskConcurrency, RunnerPool)>()
        .for_each(|(time, factor, concurrency, pool)| {
            let pool = pool_priced(pool, true, *factor, *concurrency);
            let time = to_millis(*time);
            let filling = time.saturating_mul(pool.shard.runner_ram().0);
            let shared =
                filling.checked_div(u8::from(*concurrency).into()).unwrap();
            let caps = CapabilitySet::default();
            for (ram_time, rate) in [(filling, 1.0), (shared, rate_of(&pool))] {
                let unit = ShardUnit {
                    ram_time,
                    ..ShardUnit::from_duration_and_setups(time, &[])
                };
                let mut draft = ShardDraft::new(0, &pool);
                let want = time.as_secs_f64() * f64::from(*factor) / rate;
                let estimate = draft.estimate_finish_time(&unit, &caps);
                assert!((estimate - want).abs() <= 1e-3);
                draft.take_unit(0, &unit);
                assert!((finish_of(&draft) - want).abs() <= 1e-3);
            }
        });
}

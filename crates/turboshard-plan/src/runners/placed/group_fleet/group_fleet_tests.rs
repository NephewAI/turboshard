//! Property tests for the runners that a job group's work fills.

use std::num::NonZeroU16;

use bolero::{TypeGenerator, check};
use bolero_generator::produce;

use super::*;
use crate::runners::fleet::FreeRunners;

/// A pool's profile with its free runners, or `None` for no limit.
type DrawnPool = (ShardProfile, Option<FreeRunners>);

/// Work for one or more pools, best first.
#[derive(Debug, Clone, TypeGenerator)]
struct FleetCase {
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pools: Vec<DrawnPool>,
    #[generator(0..5_000u32)]
    work: u32,
    #[generator(1..900u32)]
    longest: u32,
}

/// How many tasks a runner runs at once.
fn count_lanes(shard: &ShardProfile) -> u32 {
    u32::from(u8::from(shard.concurrency))
}

#[test]
fn the_work_fits_the_runners_counted_and_no_fewer() {
    check!().with_type::<FleetCase>().for_each(|case| {
        let pools = case.pools.iter().map(|(shard, free)| FreePool {
            shard,
            free: free.map(|free| free.0),
        });
        let fleet = GroupFleet(pools.collect());
        let work = Duration::from_secs(case.work.into());
        let longest = Duration::from_secs(case.longest.into());
        let count = fleet.count_holders(work, longest, count_lanes);
        let hold = |pool: &FreePool<'_>| {
            fleet.measure_hold(pool.shard, longest, count_lanes(pool.shard))
        };
        let count = usize::try_from(count).unwrap();
        let free = fleet.0.iter().flat_map(|pool| {
            let runners = pool.free.map_or(count, usize::from);
            std::iter::repeat_n(hold(pool), runners)
        });
        let waiting = std::iter::repeat(hold(&fleet.0[0]));
        let holds: Vec<u128> = free.chain(waiting).take(count).collect();
        let work = work.as_millis();
        assert!(holds.iter().sum::<u128>() >= work);
        let fewer = holds.split_last().map(|(_, fewer)| fewer);
        assert!(fewer.is_none_or(|holds| holds.iter().sum::<u128>() < work));
    });
}

#[test]
fn a_runner_of_the_best_pool_holds_the_longest_task_in_each_place() {
    check!().with_type::<(ShardProfile, NonZeroU16)>().for_each(
        |(shard, longest)| {
            let fleet = GroupFleet(vec![FreePool { shard, free: None }]);
            let longest = Duration::from_secs(u64::from(longest.get()));
            let lanes = count_lanes(shard);
            let filled = longest.saturating_mul(lanes).as_millis();
            assert_eq!(fleet.measure_hold(shard, longest, lanes), filled);
        },
    );
}

#[test]
fn a_slower_runner_holds_as_much_less_as_its_speed_says() {
    check!()
        .with_type::<([ShardProfile; 2], NonZeroU16)>()
        .for_each(|([best, other], longest)| {
            let pools =
                [best, other].map(|shard| FreePool { shard, free: None });
            let fleet = GroupFleet(pools.into());
            let longest = Duration::from_secs(u64::from(longest.get()));
            let speed = |shard: &ShardProfile| {
                f64::from(shard.lane_speed()) / f64::from(shard.time_factor)
            };
            let each = longest.mul_f64(speed(other) / speed(best)).as_millis();
            let hold = fleet.measure_hold(other, longest, 1);
            assert!(hold.abs_diff(each) <= 1, "{hold} ms, not {each} ms");
        });
}

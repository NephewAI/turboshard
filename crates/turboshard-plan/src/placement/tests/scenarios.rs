//! Properties of the scenarios that place a run of nephew's.

use bolero::check;

use crate::examples::{NephewRun, OverflowOnly};
use crate::free::FreeRunners;
use crate::max::{MATRIX_LIMIT, MaxRunners};
use crate::profile::TaskConcurrency;
use crate::runner_count::RunnerCount;
use crate::time::DurationMillis;
use crate::time::DurationSeconds;

#[test]
fn free_fleet_runners_go_first_and_the_rest_overflow() {
    check!()
        .with_type::<(u16, FreeRunners, Option<MaxRunners>)>()
        .for_each(|(seconds, free, cap)| {
            let seconds = DurationSeconds(u32::from(*seconds));
            let run = NephewRun::from_seconds(seconds).with_trx_free(*free);
            let Ok(placed) = run.place_runners(*cap) else {
                return;
            };
            let total = placed.total_runners().0;
            let trx = placed.runners_on(&NephewRun::trx_pool()).0;
            let starsling = placed.runners_on(&NephewRun::starsling_pool()).0;
            assert_eq!(trx.saturating_add(starsling), total);
            assert_eq!(trx, total.min(free.0));
            let planned = DurationMillis::from(seconds);
            let formula =
                RunnerCount::from_formula(planned, TaskConcurrency::default());
            let wanted = formula.0.min(cap.unwrap_or(MATRIX_LIMIT).as_count());
            assert_eq!(total, wanted);
        });
}

#[test]
fn a_nephew_run_queues_on_trx_only_when_nothing_else_can_take_it() {
    check!().with_type::<(u16, Option<MaxRunners>)>().for_each(
        |(seconds, cap)| {
            let run =
                NephewRun::from_seconds(DurationSeconds(u32::from(*seconds)))
                    .with_trx_free(FreeRunners(0));
            let Ok(placed) = run.place_runners(*cap) else {
                return;
            };
            assert!(!placed.queues_on(&NephewRun::trx_pool()));
            assert_eq!(
                placed.runners_on(&NephewRun::trx_pool()),
                RunnerCount(0)
            );
        },
    );
}

#[test]
fn the_matrix_limit_holds_and_the_plan_warns_when_it_bites() {
    check!().with_type::<u32>().for_each(|seconds| {
        let seconds = DurationSeconds(*seconds % 200_000);
        let Ok(placed) =
            OverflowOnly::from_seconds(seconds).place_runners(None)
        else {
            return;
        };
        let planned = DurationMillis::from(seconds);
        let over =
            RunnerCount::from_formula(planned, TaskConcurrency::default())
                .exceeds_matrix();
        assert_eq!(placed.warns_that_the_matrix_is_full(), over);
        assert!(placed.total_runners().0 <= 256);
    });
}

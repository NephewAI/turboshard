//! Properties of the scenarios that place a run of nephew's.

use bolero::check;

use crate::examples::{Nephew, OverflowOnly};
use crate::free::FreeRunners;
use crate::max::Max;
use crate::profile::Concurrency;
use crate::runner_count::RunnerCount;
use crate::time::Milliseconds;
use crate::time::Seconds;

#[test]
fn free_fleet_runners_go_first_and_the_rest_overflow() {
    check!()
        .with_type::<(u16, FreeRunners, Option<Max>)>()
        .for_each(|(seconds, free, cap)| {
            let seconds = Seconds(u32::from(*seconds));
            let run = Nephew::run(seconds).with_trx_free(*free);
            let Ok(placed) = run.place(*cap) else { return };
            let total = placed.runners().0;
            let trx = placed.runners_on(&Nephew::trx()).0;
            let starsling = placed.runners_on(&Nephew::starsling()).0;
            assert_eq!(trx.saturating_add(starsling), total);
            assert_eq!(trx, total.min(free.0));
            let planned = Milliseconds::from(seconds);
            let wanted =
                RunnerCount::wanted(planned, Concurrency::default(), *cap)
                    .0
                    .max(1);
            assert_eq!(total, wanted);
        });
}

#[test]
fn a_nephew_run_queues_on_trx_only_when_nothing_else_can_take_it() {
    check!()
        .with_type::<(u16, Option<Max>)>()
        .for_each(|(seconds, cap)| {
            let run = Nephew::run(Seconds(u32::from(*seconds)))
                .with_trx_free(FreeRunners(0));
            let Ok(placed) = run.place(*cap) else { return };
            assert!(!placed.queues_on(&Nephew::trx()));
            assert_eq!(placed.runners_on(&Nephew::trx()), RunnerCount(0));
        });
}

#[test]
fn the_matrix_limit_holds_and_the_plan_warns_when_it_bites() {
    check!().with_type::<u32>().for_each(|seconds| {
        let seconds = Seconds(*seconds % 200_000);
        let Ok(placed) = OverflowOnly::run(seconds).place(None) else {
            return;
        };
        let planned = Milliseconds::from(seconds);
        let over = RunnerCount::exceeds_matrix(planned, Concurrency::default());
        assert_eq!(placed.warns_that_the_matrix_is_full(), over);
        assert!(placed.runners().0 <= 256);
    });
}

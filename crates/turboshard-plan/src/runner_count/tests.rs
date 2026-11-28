//! Properties of the runner count.

use bolero::{check, produce};

mod support;

use super::*;
use support::{planned_millis, slot_capacity};

/// The most milliseconds a property adds to a planned time.
const EXTRA_LIMIT: u64 = 20_000_000;

#[test]
fn a_group_wants_at_least_one_runner() {
    check!()
        .with_generator((planned_millis(), produce::<TaskConcurrency>()))
        .for_each(|(planned, concurrency)| {
            assert!(RunnerCount::from_formula(*planned, *concurrency).0 >= 1);
        });
}

#[test]
fn more_planned_time_never_costs_more_than_one_runner() {
    check!()
        .with_generator((
            planned_millis(),
            0..EXTRA_LIMIT,
            produce::<TaskConcurrency>(),
        ))
        .for_each(|(planned, extra, concurrency)| {
            let more = DurationMillis(planned.0.saturating_add(*extra));
            let before = RunnerCount::from_formula(*planned, *concurrency);
            let after = RunnerCount::from_formula(more, *concurrency);
            assert!(after.0.saturating_add(1) >= before.0);
        });
}

#[test]
fn a_count_exceeds_the_matrix_exactly_past_its_limit() {
    check!().with_type::<RunnerCount>().for_each(|count| {
        assert_eq!(count.exceeds_matrix(), count.0 > MATRIX_LIMIT.as_count());
    });
}

#[test]
fn the_formula_is_the_fewest_runners_whose_widened_slots_hold_the_time() {
    check!()
        .with_generator((planned_millis(), produce::<TaskConcurrency>()))
        .for_each(|(planned, concurrency)| {
            let RunnerCount(got) =
                RunnerCount::from_formula(*planned, *concurrency);
            let (fit, held) =
                slot_capacity(planned.0, concurrency.as_number().get(), got);
            assert!(held >= fit - 1e-6);
            if got > 1 {
                let (_, fewer) = slot_capacity(
                    planned.0,
                    concurrency.as_number().get(),
                    got.saturating_sub(1),
                );
                assert!(fewer < fit + 1e-6);
            }
        });
}

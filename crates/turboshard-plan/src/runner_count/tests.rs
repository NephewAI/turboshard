//! Properties of the runner count.

use bolero::{check, produce};

mod support;

use super::*;
use support::{planned_millis, slot_capacity};

/// The most milliseconds a property adds to a planned time.
const EXTRA_LIMIT: u64 = 20_000_000;

#[test]
fn a_group_wants_at_least_one_runner_and_never_more_than_its_cap() {
    check!()
        .with_generator((
            planned_millis(),
            produce::<TaskConcurrency>(),
            produce::<Option<MaxRunners>>(),
        ))
        .for_each(|(planned, concurrency, cap)| {
            let RunnerCount(wanted) =
                RunnerCount::fit_to_cap(*planned, *concurrency, *cap);
            assert!(wanted >= 1);
            assert!(wanted <= cap.unwrap_or(MATRIX_LIMIT).as_count());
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
            let before = RunnerCount::fit_to_cap(*planned, *concurrency, None);
            let after = RunnerCount::fit_to_cap(more, *concurrency, None);
            assert!(after.0.saturating_add(1) >= before.0);
        });
}

#[test]
fn without_a_cap_the_formula_is_held_to_the_matrix_limit() {
    check!()
        .with_generator((planned_millis(), produce::<TaskConcurrency>()))
        .for_each(|(planned, concurrency)| {
            let formula = RunnerCount::from_formula(*planned, *concurrency);
            let wanted = RunnerCount::fit_to_cap(*planned, *concurrency, None);
            assert_eq!(wanted.0, formula.0.clamp(1, MATRIX_LIMIT.as_count()));
            let over = RunnerCount::exceeds_matrix(*planned, *concurrency);
            assert_eq!(over, formula.0 > MATRIX_LIMIT.as_count());
        });
}

#[test]
fn a_looser_cap_never_wants_fewer_runners() {
    check!()
        .with_generator((
            planned_millis(),
            produce::<TaskConcurrency>(),
            produce::<MaxRunners>(),
            produce::<MaxRunners>(),
        ))
        .for_each(|(planned, concurrency, first, second)| {
            let (low, high) = if first <= second {
                (first, second)
            } else {
                (second, first)
            };
            let narrow =
                RunnerCount::fit_to_cap(*planned, *concurrency, Some(*low));
            let wide =
                RunnerCount::fit_to_cap(*planned, *concurrency, Some(*high));
            assert!(narrow <= wide);
        });
}

#[test]
fn a_group_gets_the_fewest_runners_whose_widened_slots_hold_its_time() {
    check!()
        .with_generator((
            planned_millis(),
            produce::<TaskConcurrency>(),
            produce::<Option<MaxRunners>>(),
        ))
        .for_each(|(planned, concurrency, cap)| {
            let cap = *cap.as_ref().unwrap_or(&MATRIX_LIMIT);
            let RunnerCount(got) =
                RunnerCount::fit_to_cap(*planned, *concurrency, Some(cap));
            let (fit, held) =
                slot_capacity(planned.0, concurrency.as_number().get(), got);
            assert!(held >= fit - 1e-6 || got == cap.as_count());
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

#[test]
fn the_formula_alone_is_the_fewest_runners_up_to_u16_max() {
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

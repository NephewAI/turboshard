//! Properties of the runner count.

use bolero::{check, produce};

mod support;

use super::*;
use support::{capacity, planned};

/// The most milliseconds a property adds to a planned time.
const EXTRA_LIMIT: u64 = 20_000_000;

#[test]
fn a_group_wants_at_least_one_runner_and_never_more_than_its_cap() {
    check!()
        .with_generator((
            planned(),
            produce::<Concurrency>(),
            produce::<Option<Max>>(),
        ))
        .for_each(|(planned, concurrency, cap)| {
            let RunnerCount(wanted) =
                RunnerCount::wanted(*planned, *concurrency, *cap);
            assert!(wanted >= 1);
            assert!(wanted <= cap.unwrap_or(MATRIX_LIMIT).get());
        });
}

#[test]
fn more_planned_time_never_costs_more_than_one_runner() {
    check!()
        .with_generator((planned(), 0..EXTRA_LIMIT, produce::<Concurrency>()))
        .for_each(|(planned, extra, concurrency)| {
            let more = Milliseconds(planned.0.saturating_add(*extra));
            let before = RunnerCount::wanted(*planned, *concurrency, None);
            let after = RunnerCount::wanted(more, *concurrency, None);
            assert!(after.0.saturating_add(1) >= before.0);
        });
}

#[test]
fn without_a_cap_the_formula_is_held_to_the_matrix_limit() {
    check!()
        .with_generator((planned(), produce::<Concurrency>()))
        .for_each(|(planned, concurrency)| {
            let formula = RunnerCount::formula(*planned, *concurrency);
            let wanted = RunnerCount::wanted(*planned, *concurrency, None);
            assert_eq!(wanted.0, formula.0.clamp(1, MATRIX_LIMIT.get()));
            let over = RunnerCount::exceeds_matrix(*planned, *concurrency);
            assert_eq!(over, formula.0 > MATRIX_LIMIT.get());
        });
}

#[test]
fn a_looser_cap_never_wants_fewer_runners() {
    check!()
        .with_generator((
            planned(),
            produce::<Concurrency>(),
            produce::<Max>(),
            produce::<Max>(),
        ))
        .for_each(|(planned, concurrency, first, second)| {
            let (low, high) = if first <= second {
                (first, second)
            } else {
                (second, first)
            };
            let narrow =
                RunnerCount::wanted(*planned, *concurrency, Some(*low));
            let wide = RunnerCount::wanted(*planned, *concurrency, Some(*high));
            assert!(narrow <= wide);
        });
}

#[test]
fn a_group_gets_the_fewest_runners_whose_widened_slots_hold_its_time() {
    check!()
        .with_generator((
            planned(),
            produce::<Concurrency>(),
            produce::<Option<Max>>(),
        ))
        .for_each(|(planned, concurrency, cap)| {
            let cap = *cap.as_ref().unwrap_or(&MATRIX_LIMIT);
            let RunnerCount(got) =
                RunnerCount::wanted(*planned, *concurrency, Some(cap));
            let (fit, held) = capacity(planned.0, concurrency.get().get(), got);
            assert!(held >= fit - 1e-6 || got == cap.get());
            if got > 1 {
                let (_, fewer) = capacity(
                    planned.0,
                    concurrency.get().get(),
                    got.saturating_sub(1),
                );
                assert!(fewer < fit + 1e-6);
            }
        });
}

#[test]
fn the_formula_alone_is_the_fewest_runners_up_to_u16_max() {
    check!()
        .with_generator((planned(), produce::<Concurrency>()))
        .for_each(|(planned, concurrency)| {
            let RunnerCount(got) = RunnerCount::formula(*planned, *concurrency);
            let (fit, held) = capacity(planned.0, concurrency.get().get(), got);
            assert!(held >= fit - 1e-6);
            if got > 1 {
                let (_, fewer) = capacity(
                    planned.0,
                    concurrency.get().get(),
                    got.saturating_sub(1),
                );
                assert!(fewer < fit + 1e-6);
            }
        });
}

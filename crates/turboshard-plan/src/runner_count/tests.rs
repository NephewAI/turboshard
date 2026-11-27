//! Properties of the runner count.

use bolero::check;

use super::*;

/// The most milliseconds a property adds to a planned time.
const EXTRA_LIMIT: u32 = 20_000_000;

#[test]
fn a_group_wants_at_least_one_runner_and_never_more_than_its_cap() {
    check!()
        .with_type::<(GroupMilliseconds, Concurrency, Option<Max>)>()
        .for_each(|(planned, concurrency, cap)| {
            let RunnerCount(wanted) =
                RunnerCount::wanted(*planned, *concurrency, *cap);
            assert!(wanted >= 1);
            assert!(wanted <= cap.unwrap_or(MATRIX_LIMIT).0);
        });
}

#[test]
fn more_planned_time_never_costs_more_than_one_runner() {
    check!()
        .with_generator((
            bolero::produce::<GroupMilliseconds>(),
            0..EXTRA_LIMIT,
            bolero::produce::<Concurrency>(),
        ))
        .for_each(|(planned, extra, concurrency)| {
            let more = GroupMilliseconds(planned.0.saturating_add(*extra));
            let before = RunnerCount::wanted(*planned, *concurrency, None);
            let after = RunnerCount::wanted(more, *concurrency, None);
            assert!(after.0.saturating_add(1) >= before.0);
        });
}

#[test]
fn without_a_cap_the_formula_is_held_to_the_matrix_limit() {
    check!()
        .with_type::<(GroupMilliseconds, Concurrency)>()
        .for_each(|(planned, concurrency)| {
            let formula = RunnerCount::formula(*planned, *concurrency);
            let wanted = RunnerCount::wanted(*planned, *concurrency, None);
            assert_eq!(wanted.0, formula.0.clamp(1, MATRIX_LIMIT.0));
            let over = RunnerCount::exceeds_matrix(*planned, *concurrency);
            assert_eq!(over, formula.0 > MATRIX_LIMIT.0);
        });
}

#[test]
fn a_looser_cap_never_wants_fewer_runners() {
    check!()
        .with_type::<(GroupMilliseconds, Concurrency, Max, Max)>()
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

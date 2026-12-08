//! Property tests for the runner count.

use bolero::{check, produce};

mod helpers;

use super::*;
use helpers::count_formula::{planned_millis, slot_capacity};

/// The most milliseconds that a property adds to a planned time.
const EXTRA_LIMIT: u64 = 20_000_000;

#[test]
fn more_planned_time_never_costs_more_than_one_runner() {
    check!()
        .with_generator((
            planned_millis(),
            0..EXTRA_LIMIT,
            produce::<TaskConcurrency>(),
        ))
        .for_each(|(planned, extra, concurrency)| {
            let more = planned.saturating_add(Duration::from_millis(*extra));
            let before = RunnerCount::from_formula(*planned, *concurrency);
            let after = RunnerCount::from_formula(more, *concurrency);
            assert!(after.0.saturating_add(1) >= before.0);
        });
}

#[test]
fn a_count_exceeds_the_matrix_exactly_past_its_limit() {
    check!().with_type::<u16>().exhaustive().for_each(|count| {
        let past = *count > u16::from(MATRIX_LIMIT);
        assert_eq!(RunnerCount(*count).exceeds_matrix(), past);
    });
}

#[test]
fn the_formula_is_the_fewest_runners_whose_widened_slots_hold_the_time() {
    check!()
        .with_generator((planned_millis(), produce::<TaskConcurrency>()))
        .for_each(|(planned, concurrency)| {
            let RunnerCount(got) =
                RunnerCount::from_formula(*planned, *concurrency);
            assert!(got >= 1);
            let (fit, held) =
                slot_capacity(*planned, u8::from(*concurrency), got);
            assert!(held >= fit - 1e-6);
            if got > 1 {
                let (_, fewer) = slot_capacity(
                    *planned,
                    u8::from(*concurrency),
                    got.saturating_sub(1),
                );
                assert!(fewer < fit + 1e-6);
            }
        });
}

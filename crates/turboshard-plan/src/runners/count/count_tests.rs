//! Property tests for the runner count.

use bolero::{check, produce};

mod helpers;

use super::*;
use crate::runners::profile::PairSpeed;
use helpers::{planned_millis, slot_capacity};

/// The most milliseconds that a property adds to a planned time.
const EXTRA_LIMIT: u64 = 20_000_000;

#[test]
fn more_planned_time_never_costs_more_than_one_runner() {
    check!()
        .with_generator((
            planned_millis(),
            0..EXTRA_LIMIT,
            produce::<ShardProfile>(),
        ))
        .for_each(|(planned, extra, shard)| {
            let more = planned.saturating_add(Duration::from_millis(*extra));
            let before = RunnerCount::from_formula(*planned, shard);
            let after = RunnerCount::from_formula(more, shard);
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
        .with_generator((planned_millis(), produce::<ShardProfile>()))
        .for_each(|(planned, shard)| {
            let RunnerCount(got) = RunnerCount::from_formula(*planned, shard);
            assert!(got >= 1);
            if got == u16::MAX {
                return;
            }
            let lanes = u8::from(shard.concurrency);
            let percent = u8::from(shard.pair_speed);
            let scaled = shard.time_factor.scale_duration(*planned);
            let (fit, held) = slot_capacity(scaled, lanes, percent, got);
            assert!(held >= fit - 1e-6);
            if got > 1 {
                let fewer_runners = got.saturating_sub(1);
                let (_, fewer) =
                    slot_capacity(scaled, lanes, percent, fewer_runners);
                assert!(fewer < fit + 1e-6);
            }
        });
}

#[test]
fn a_faster_pair_never_wants_more_runners() {
    check!()
        .with_generator((
            planned_millis(),
            produce::<PairSpeed>(),
            produce::<PairSpeed>(),
        ))
        .for_each(|(planned, one, other)| {
            let with = |pair_speed| ShardProfile {
                pair_speed,
                ..ShardProfile::default()
            };
            let slower =
                RunnerCount::from_formula(*planned, &with(*one.min(other)));
            let faster =
                RunnerCount::from_formula(*planned, &with(*one.max(other)));
            assert!(faster <= slower);
        });
}

#[test]
fn the_pair_speed_matters_only_at_a_concurrency_of_two() {
    check!()
        .with_generator((planned_millis(), produce::<ShardProfile>()))
        .for_each(|(planned, shard)| {
            let usual = ShardProfile {
                pair_speed: PairSpeed::default(),
                ..*shard
            };
            let with = RunnerCount::from_formula(*planned, shard);
            let without = RunnerCount::from_formula(*planned, &usual);
            assert!(u8::from(shard.concurrency) == 2 || with == without);
        });
}

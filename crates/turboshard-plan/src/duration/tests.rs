//! Properties of the planner's views of `Duration`.

use bolero::check;

use super::*;

#[test]
fn rounding_up_gives_the_next_whole_second() {
    check!()
        .with_type::<(u32, bool)>()
        .for_each(|(secs, extra)| {
            let whole = Duration::from_secs(u64::from(*secs));
            let time =
                whole.saturating_add(Duration::from_millis(u64::from(*extra)));
            let rounded = round_up_seconds(time);
            assert_eq!(rounded.subsec_nanos(), 0);
            assert!(rounded >= time);
            assert!(rounded < time.saturating_add(Duration::from_secs(1)));
        });
}

#[test]
fn a_float_of_milliseconds_is_exact_up_to_what_a_u32_holds() {
    check!().with_type::<u64>().for_each(|millis| {
        let float = to_float_millis(Duration::from_millis(*millis));
        let held = u32::try_from(*millis).unwrap_or(u32::MAX);
        assert_eq!(float.to_bits(), f64::from(held).to_bits());
    });
}

#[test]
fn a_sum_adds_the_times_and_stops_at_the_most_a_duration_holds() {
    check!().with_type::<Vec<Duration>>().for_each(|times| {
        let each = times.iter().copied();
        let exact =
            each.clone().try_fold(Duration::ZERO, Duration::checked_add);
        let sum = sum_saturating(each);
        assert_eq!(sum, exact.unwrap_or(Duration::MAX));
    });
}

#[test]
fn the_aggregator_sums_the_times_it_is_given() {
    check!().with_type::<Vec<Duration>>().for_each(|times| {
        let sums: Vec<Duration> =
            sum_durations(times.iter().map(|time| (time,))).collect();
        assert_eq!(sums, vec![sum_saturating(times.iter().copied())]);
    });
}

#[test]
fn the_mean_is_within_half_a_time_of_the_total_and_zero_over_none() {
    check!()
        .with_type::<(u32, u8)>()
        .for_each(|(millis, count)| {
            let total = u128::from(*millis);
            let count = usize::from(*count);
            let size = u128::try_from(count).unwrap_or(0);
            let mean =
                average_over(Duration::from_millis(u64::from(*millis)), count);
            let held = mean.as_millis().saturating_mul(size);
            let spread = held.abs_diff(total);
            assert!(
                count == 0 && mean.is_zero()
                    || spread.saturating_mul(2) <= size
            );
        });
}

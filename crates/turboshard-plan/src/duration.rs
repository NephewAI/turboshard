//! Rounding, summing and averaging helpers for `std::time::Duration`.

use std::time::Duration;

/// Rounds a time up to whole seconds, so any non-zero time plans as at least
/// one second.
pub(crate) fn round_up_seconds(time: Duration) -> Duration {
    Duration::from_secs(
        time.as_secs()
            .saturating_add(u64::from(time.subsec_nanos() > 0)),
    )
}

/// Sums the times, stopping at the largest value a `Duration` can hold instead
/// of overflowing.
pub(crate) fn sum_saturating(
    times: impl Iterator<Item = Duration>,
) -> Duration {
    times.fold(Duration::ZERO, Duration::saturating_add)
}

/// Averages `count` times in whole milliseconds, rounded to nearest, and
/// returns zero for no times.
pub(crate) fn average_over(total: Duration, count: usize) -> Duration {
    let count = u128::try_from(count).unwrap_or(u128::MAX);
    let half = count.checked_div(2).unwrap_or(0);
    let millis = total.as_millis().saturating_add(half);
    let mean = millis.checked_div(count).unwrap_or(0);
    Duration::from_millis(u64::try_from(mean).unwrap_or(u64::MAX))
}

/// Sums the times for an Ascent aggregate, stopping at the largest value a
/// `Duration` can hold.
pub(crate) fn sum_durations<'a>(
    times: impl Iterator<Item = (&'a Duration,)>,
) -> impl Iterator<Item = Duration> {
    std::iter::once(sum_saturating(times.map(|(time,)| *time)))
}

#[cfg(test)]
mod duration_tests;

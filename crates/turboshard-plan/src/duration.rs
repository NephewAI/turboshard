//! Rounding and float views of `std::time::Duration`, for the planner.

use std::time::Duration;

/// This time rounded up to whole seconds, so any time plans as a second.
pub(crate) fn round_up_seconds(time: Duration) -> Duration {
    Duration::from_secs(
        time.as_secs()
            .saturating_add(u64::from(time.subsec_nanos() > 0)),
    )
}

/// The time's whole milliseconds as a float, held to what a `u32` holds.
pub(crate) fn to_float_millis(time: Duration) -> f64 {
    u32::try_from(time.as_millis()).map_or(f64::from(u32::MAX), f64::from)
}

/// The sum of the times, held to what a `Duration` holds.
pub(crate) fn sum_saturating(
    times: impl Iterator<Item = Duration>,
) -> Duration {
    times.fold(Duration::ZERO, Duration::saturating_add)
}

/// The mean of `count` times, in rounded whole milliseconds; zero over none.
pub(crate) fn average_over(total: Duration, count: usize) -> Duration {
    let count = u128::try_from(count).unwrap_or(u128::MAX);
    let half = count.checked_div(2).unwrap_or(0);
    let millis = total.as_millis().saturating_add(half);
    let mean = millis.checked_div(count).unwrap_or(0);
    Duration::from_millis(u64::try_from(mean).unwrap_or(u64::MAX))
}

/// Ascent's `sum` over times, held to what a `Duration` holds.
pub(crate) fn sum_durations<'a>(
    times: impl Iterator<Item = (&'a Duration,)>,
) -> impl Iterator<Item = Duration> {
    std::iter::once(sum_saturating(times.map(|(time,)| *time)))
}

#[cfg(test)]
mod tests;

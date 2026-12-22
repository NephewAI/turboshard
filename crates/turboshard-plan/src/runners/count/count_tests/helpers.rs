//! The helpers that the tests of this module share.

use bolero::ValueGenerator;
use std::time::Duration;

/// Returns the planned time in slots and the slots that `runners` runners hold.
pub(crate) fn slot_capacity(
    planned: Duration,
    concurrency: u8,
    shared_speed: u8,
    runners: u16,
) -> (f64, f64) {
    let share = if concurrency == 1 {
        1.0
    } else {
        f64::from(shared_speed) / 100.0
    };
    let per_runner = 120.0 * f64::from(concurrency) * share;
    let fit = f64::from(u32::try_from(planned.as_millis()).unwrap_or(u32::MAX))
        / 1000.0
        / per_runner;
    let widen = (1.0 + (fit.ceil() - 8.0) / 40.0).clamp(1.0, 1.35);
    (fit, f64::from(runners) * widen)
}

/// Generates planned times up to what a large run holds.
pub(crate) fn planned_millis() -> impl ValueGenerator<Output = Duration> {
    (0..200_000_000u64).map_gen(Duration::from_millis)
}

//! Runner count helpers: the formula as the ADR writes it.

/// The planned time in slots, and the slots `runners` runners hold, by the ADR.
pub(super) fn capacity(
    planned: u32,
    concurrency: u8,
    runners: u16,
) -> (f64, f64) {
    let share = if concurrency == 2 { 7.0 / 10.0 } else { 1.0 };
    let per_runner = 120.0 * f64::from(concurrency) * share;
    let fit = f64::from(planned) / 1000.0 / per_runner;
    let widen = (1.0 + (fit.ceil() - 8.0) / 40.0).clamp(1.0, 1.35);
    (fit, f64::from(runners) * widen)
}

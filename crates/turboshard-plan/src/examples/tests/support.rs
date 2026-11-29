//! The formula's runners for the example runs.

use crate::error::TaskCount;
use crate::profile::TaskConcurrency;
use crate::runner_count::RunnerCount;
use crate::time::{DurationMillis, DurationSeconds};

/// The runners the formula wants for tasks that each take this long.
pub(super) fn formula_runners(
    tasks: TaskCount,
    each: DurationSeconds,
    concurrency: TaskConcurrency,
) -> RunnerCount {
    let seconds = DurationSeconds(tasks.0.saturating_mul(each.0));
    RunnerCount::from_formula(DurationMillis::from(seconds), concurrency)
}

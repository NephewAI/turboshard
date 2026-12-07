//! Helpers that compute the formula's runners for the example runs.

use std::time::Duration;

use super::TASK_SECONDS;
use crate::runners::count::RunnerCount;
use crate::runners::max::{MATRIX_LIMIT, MaxRunners};
use crate::runners::profile::TaskConcurrency;
use crate::shards::plan::ReportCount;

/// Returns the runners that the formula wants for tasks that each take this
/// long.
pub(crate) fn formula_runners(
    tasks: ReportCount,
    each: Duration,
    concurrency: TaskConcurrency,
) -> RunnerCount {
    RunnerCount::from_formula(each.saturating_mul(tasks.0), concurrency)
}

/// Returns the formula's runners for the default concurrency, within the cap.
pub(crate) fn capped_runners(
    tasks: ReportCount,
    cap: Option<MaxRunners>,
) -> usize {
    let each = TASK_SECONDS;
    let wanted = formula_runners(tasks, each, TaskConcurrency::default());
    let ceiling = u16::from(cap.unwrap_or(MATRIX_LIMIT));
    usize::from(wanted.0.min(ceiling))
}

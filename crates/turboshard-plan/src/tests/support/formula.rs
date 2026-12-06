//! The formula's runners for the example runs.

use std::time::Duration;

use super::TASK_SECONDS;
use crate::max_runners::{MATRIX_LIMIT, MaxRunners};
use crate::runner_count::RunnerCount;
use crate::shard_plan::ReportCount;
use crate::shard_profile::TaskConcurrency;

/// The runners the formula wants for tasks that each take this long.
pub(crate) fn formula_runners(
    tasks: ReportCount,
    each: Duration,
    concurrency: TaskConcurrency,
) -> RunnerCount {
    RunnerCount::from_formula(each.saturating_mul(tasks.0), concurrency)
}

/// The formula's runners for the default concurrency, within the cap.
pub(crate) fn capped_runners(
    tasks: ReportCount,
    cap: Option<MaxRunners>,
) -> usize {
    let each = TASK_SECONDS;
    let wanted = formula_runners(tasks, each, TaskConcurrency::default());
    let ceiling = u16::from(cap.unwrap_or(MATRIX_LIMIT));
    usize::from(wanted.0.min(ceiling))
}

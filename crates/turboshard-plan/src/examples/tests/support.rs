//! The formula's runners for the example runs.

use crate::duration::{DurationMillis, DurationSeconds};
use crate::examples::ExampleRuns;
use crate::max_runners::{MATRIX_LIMIT, MaxRunners};
use crate::plan_error::TaskCount;
use crate::runner_count::RunnerCount;
use crate::shard_profile::TaskConcurrency;

/// The runners the formula wants for tasks that each take this long.
pub(super) fn formula_runners(
    tasks: TaskCount,
    each: DurationSeconds,
    concurrency: TaskConcurrency,
) -> RunnerCount {
    let seconds = DurationSeconds(tasks.0.saturating_mul(each.0));
    RunnerCount::from_formula(DurationMillis::from(seconds), concurrency)
}

/// The formula's runners for the default concurrency, within the cap.
pub(super) fn capped_runners(
    tasks: TaskCount,
    cap: Option<MaxRunners>,
) -> usize {
    let each = ExampleRuns::TASK_SECONDS;
    let wanted = formula_runners(tasks, each, TaskConcurrency::default());
    let ceiling = cap.unwrap_or(MATRIX_LIMIT).as_count();
    usize::from(wanted.0.min(ceiling))
}

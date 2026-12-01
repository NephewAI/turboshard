//! How long each step took, measured here and never in the planner.

use std::future::Future;
use std::time::Instant;

use bolero_generator::TypeGenerator;
use serde::Serialize;
use turboshard_plan::DurationMillis;

/// A step's result and how long it took.
#[derive(Debug)]
pub(super) struct TimedStep<T> {
    /// What the step returned.
    pub(super) value: T,
    /// Its wall time.
    pub(super) took: DurationMillis,
}

/// The steps of a plan, as plan.json records them.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TypeGenerator,
)]
pub(super) struct PlanTimings {
    /// Building and hashing the graph.
    pub(super) hash: DurationMillis,
    /// The cache query.
    pub(super) cache: DurationMillis,
    /// The fleet probes.
    pub(super) probes: DurationMillis,
    /// Finding the recent plan.
    pub(super) recent_plan: DurationMillis,
    /// The planner.
    pub(super) plan: DurationMillis,
}

impl PlanTimings {
    /// These timings with the cache query's and the planner's added.
    pub(super) const fn with_query_and_plan_times(
        self,
        cache: DurationMillis,
        plan: DurationMillis,
    ) -> Self {
        Self {
            cache,
            plan,
            ..self
        }
    }
}

impl<T> TimedStep<T> {
    /// Runs the step and times it.
    pub(super) async fn run_and_time(work: impl Future<Output = T>) -> Self {
        let start = Instant::now();
        let value = work.await;
        Self {
            value,
            took: Self::measure_millis_since(start),
        }
    }

    /// Runs a step that doesn't wait, and times it.
    pub(super) fn run_sync_and_time(work: impl FnOnce() -> T) -> Self {
        let start = Instant::now();
        let value = work();
        Self {
            value,
            took: Self::measure_millis_since(start),
        }
    }

    /// The milliseconds since `start`.
    fn measure_millis_since(start: Instant) -> DurationMillis {
        DurationMillis(
            u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
        )
    }
}

#[cfg(test)]
mod tests;

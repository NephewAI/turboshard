//! How long each step took, measured here and never in the planner.

use std::future::Future;
use std::time::Instant;

use serde::Serialize;
use turboshard_plan::Milliseconds;

/// A step's result and how long it took.
#[derive(Debug)]
pub(super) struct Timed<T> {
    /// What the step returned.
    pub(super) value: T,
    /// Its wall time.
    pub(super) took: Milliseconds,
}

/// The steps of a plan, as plan.json records them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub(super) struct Timings {
    /// Building and hashing the graph.
    pub(super) hash: Milliseconds,
    /// The cache query.
    pub(super) cache: Milliseconds,
    /// The fleet probes.
    pub(super) probes: Milliseconds,
    /// Finding the recent plan.
    pub(super) recent_plan: Milliseconds,
    /// The planner.
    pub(super) plan: Milliseconds,
}

impl<T> Timed<T> {
    /// Runs the step and times it.
    pub(super) async fn of(work: impl Future<Output = T>) -> Self {
        let start = Instant::now();
        let value = work.await;
        Self {
            value,
            took: Self::since(start),
        }
    }

    /// Runs a step that doesn't wait, and times it.
    pub(super) fn now(work: impl FnOnce() -> T) -> Self {
        let start = Instant::now();
        let value = work();
        Self {
            value,
            took: Self::since(start),
        }
    }

    /// The milliseconds since `start`.
    fn since(start: Instant) -> Milliseconds {
        Milliseconds(
            u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
        )
    }
}

#[cfg(test)]
mod tests;

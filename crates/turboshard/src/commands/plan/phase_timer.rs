//! The stopwatch that logs how long each phase of the plan took.

use std::fmt::Display;
use std::future::Future;
use std::time::Instant;

use crate::logging::PHASE_TARGET;

/// # Phase Timer
///
/// Times one phase of the plan by wall clock from its creation, and logs one
/// info line, which prints at every log level, such as
/// `hashed 5680 tasks in 2.41 s` when the phase ends.
pub(super) struct PhaseTimer {
    /// When the phase began.
    started: Instant,
}

impl PhaseTimer {
    /// Starts timing a phase now.
    pub(super) fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }

    /// Logs `what` happened and the seconds since the timer started.
    pub(super) fn log_phase(self, what: impl Display) {
        let seconds = self.started.elapsed().as_secs_f64();
        tracing::info!(target: PHASE_TARGET, "{what} in {seconds:.2} s");
    }

    /// Waits for `phase` and logs `what` with how long it took.
    pub(super) async fn time_future<T>(
        what: impl Display,
        phase: impl Future<Output = T>,
    ) -> T {
        let timer = Self::new();
        let done = phase.await;
        timer.log_phase(what);
        done
    }

    /// Runs `phase` and logs `what` with how long it took.
    pub(super) fn time_work<T>(
        what: impl Display,
        phase: impl FnOnce() -> T,
    ) -> T {
        let timer = Self::new();
        let done = phase();
        timer.log_phase(what);
        done
    }
}

//! This module holds how long a cancelled step's process has to exit after each
//! signal.

use std::time::Duration;

use super::SetupContexts;

/// # Stop Graces
///
/// How long the process of a cancelled step has to exit after each signal. The
/// runner sends `SIGINT`, then `SIGTERM`, then kills the process group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopGraces {
    /// The time between the `SIGINT` and the `SIGTERM`.
    pub interrupt: Duration,
    /// The time between the `SIGTERM` and the kill.
    pub terminate: Duration,
}

impl Default for StopGraces {
    /// The runner's times: 7.5 seconds, then 2.5 seconds.
    fn default() -> Self {
        Self {
            interrupt: Duration::from_millis(7500),
            terminate: Duration::from_millis(2500),
        }
    }
}

impl SetupContexts {
    /// # Stop Graces Setter
    ///
    /// Gives a cancelled step's process these times to exit after each signal.
    #[must_use]
    pub fn with_stop_graces(mut self, stop: StopGraces) -> Self {
        self.stop = stop;
        self
    }
}

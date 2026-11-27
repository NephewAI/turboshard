//! Why the contexts couldn't be made.

use crate::environment::Reason;

/// Why the contexts couldn't be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContextError {
    /// `GITHUB_WORKSPACE` is unset.
    #[error("GITHUB_WORKSPACE isn't set, so there is nowhere to run setups")]
    NoWorkspace,
    /// `RUNNER_TEMP` is unset.
    #[error("RUNNER_TEMP isn't set, so setups have nowhere to put their files")]
    NoTemp,
    /// The event file isn't JSON.
    #[error("couldn't read the event file: {reason}")]
    Event {
        /// What went wrong.
        reason: Reason,
    },
    /// The matrix entry didn't serialize.
    #[error("the shard entry isn't JSON: {reason}")]
    Matrix {
        /// What went wrong.
        reason: Reason,
    },
}

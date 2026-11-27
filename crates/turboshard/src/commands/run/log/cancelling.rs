//! The run the log says is being cancelled.

use crate::environment::{EventName, RunId};

/// The run the log says is being cancelled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cancelling {
    /// The run's id.
    pub run: RunId,
    /// The event it ran for.
    pub event: EventName,
}

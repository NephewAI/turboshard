//! Events below the levels that annotate.

use super::raise::RaiseEvent;

/// Raises an event at debug level.
pub struct AtDebug;

/// Raises an event at trace level.
pub struct AtTrace;

impl RaiseEvent for AtDebug {
    fn raise_event(marker: &str) {
        tracing::debug!("{marker}");
    }
}

impl RaiseEvent for AtTrace {
    fn raise_event(marker: &str) {
        tracing::trace!("{marker}");
    }
}

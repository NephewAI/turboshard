//! Events below the levels that annotate.

use super::raise::RaiseEvent;

/// Raises at debug.
pub struct AtDebug;

/// Raises at trace.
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

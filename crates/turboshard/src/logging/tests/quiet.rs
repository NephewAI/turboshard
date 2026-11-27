//! Events below the levels that annotate.

use super::raise::Raise;

/// Raises at debug.
pub struct AtDebug;

/// Raises at trace.
pub struct AtTrace;

impl Raise for AtDebug {
    fn raise(marker: &str) {
        tracing::debug!("{marker}");
    }
}

impl Raise for AtTrace {
    fn raise(marker: &str) {
        tracing::trace!("{marker}");
    }
}

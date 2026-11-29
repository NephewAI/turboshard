//! Events from another crate's target.

use super::raise::RaiseEvent;

/// Raises at error from another crate's target.
pub struct ForeignError;

/// Raises at warn from another crate's target.
pub struct ForeignWarn;

impl RaiseEvent for ForeignError {
    fn raise_event(marker: &str) {
        tracing::error!(target: "hyper::client", "{marker}");
    }
}

impl RaiseEvent for ForeignWarn {
    fn raise_event(marker: &str) {
        tracing::warn!(target: "hyper::client", "{marker}");
    }
}

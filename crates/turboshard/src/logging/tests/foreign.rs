//! Events from another crate's target.

use super::raise::Raise;

/// Raises at error from another crate's target.
pub struct ForeignError;

/// Raises at warn from another crate's target.
pub struct ForeignWarn;

impl Raise for ForeignError {
    fn raise(marker: &str) {
        tracing::error!(target: "hyper::client", "{marker}");
    }
}

impl Raise for ForeignWarn {
    fn raise(marker: &str) {
        tracing::warn!(target: "hyper::client", "{marker}");
    }
}

//! Events raised at a fixed level, which a macro can't take at run time.

/// An event raised at one fixed tracing level.
pub trait Raise {
    /// Raises an event whose message is `marker`.
    fn raise(marker: &str);
}

/// Raises at error.
pub struct AtError;

/// Raises at warn.
pub struct AtWarn;

/// Raises at info.
pub struct AtInfo;

impl Raise for AtError {
    fn raise(marker: &str) {
        tracing::error!("{marker}");
    }
}

impl Raise for AtWarn {
    fn raise(marker: &str) {
        tracing::warn!("{marker}");
    }
}

impl Raise for AtInfo {
    fn raise(marker: &str) {
        tracing::info!("{marker}");
    }
}

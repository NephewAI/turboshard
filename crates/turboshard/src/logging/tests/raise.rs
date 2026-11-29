//! Events raised at a fixed level, which a macro can't take at run time.

/// An event raised at one fixed tracing level.
pub trait RaiseEvent {
    /// Raises an event whose message is `marker`.
    fn raise_event(marker: &str);
}

/// Raises at error.
pub struct AtError;

/// Raises at warn.
pub struct AtWarn;

/// Raises at info.
pub struct AtInfo;

impl RaiseEvent for AtError {
    fn raise_event(marker: &str) {
        tracing::error!("{marker}");
    }
}

impl RaiseEvent for AtWarn {
    fn raise_event(marker: &str) {
        tracing::warn!("{marker}");
    }
}

impl RaiseEvent for AtInfo {
    fn raise_event(marker: &str) {
        tracing::info!("{marker}");
    }
}

//! Events raised at a fixed level, because a tracing macro cannot take its
//! level at run time.

/// A function that raises an event at one fixed tracing level.
pub trait RaiseEvent {
    /// Raises an event whose message is `marker`.
    fn raise_event(marker: &str);
}

/// Raises an event at error level.
pub struct AtError;

/// Raises an event at warn level.
pub struct AtWarn;

/// Raises an event at info level.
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

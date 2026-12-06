//! How serious an event is, as tracing levels.

use bolero_generator::TypeGenerator;

use super::quiet::{AtDebug, AtTrace};
use super::raise::{AtError, AtInfo, AtWarn, RaiseEvent};
use tracing_subscriber::filter::LevelFilter;

/// How serious an event is, as tracing levels.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum EventSeverity {
    /// `error!`.
    Error,
    /// `warn!`.
    Warn,
    /// `info!`.
    Info,
    /// `debug!`.
    Debug,
    /// `trace!`.
    Trace,
}

impl EventSeverity {
    /// The log level at which this severity first shows.
    pub const fn to_log_level(self) -> LevelFilter {
        match self {
            Self::Error => LevelFilter::ERROR,
            Self::Warn => LevelFilter::WARN,
            Self::Info => LevelFilter::INFO,
            Self::Debug => LevelFilter::DEBUG,
            Self::Trace => LevelFilter::TRACE,
        }
    }

    /// Raises an event of this severity.
    pub fn emit_event(self, marker: &str) {
        match self {
            Self::Error => AtError::raise_event(marker),
            Self::Warn => AtWarn::raise_event(marker),
            Self::Info => AtInfo::raise_event(marker),
            Self::Debug => AtDebug::raise_event(marker),
            Self::Trace => AtTrace::raise_event(marker),
        }
    }
}

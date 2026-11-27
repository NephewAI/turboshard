//! How serious an event is, as tracing levels.

use bolero_generator::TypeGenerator;

use super::quiet::{AtDebug, AtTrace};
use super::raise::{AtError, AtInfo, AtWarn, Raise};
use crate::environment::LogLevel;

/// How serious an event is, as tracing levels.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub enum Severity {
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

impl Severity {
    /// The log level at which this severity first shows.
    pub const fn level(self) -> LogLevel {
        match self {
            Self::Error => LogLevel::Error,
            Self::Warn => LogLevel::Warn,
            Self::Info => LogLevel::Info,
            Self::Debug => LogLevel::Debug,
            Self::Trace => LogLevel::Trace,
        }
    }

    /// Raises an event of this severity.
    pub fn emit(self, marker: &str) {
        match self {
            Self::Error => AtError::raise(marker),
            Self::Warn => AtWarn::raise(marker),
            Self::Info => AtInfo::raise(marker),
            Self::Debug => AtDebug::raise(marker),
            Self::Trace => AtTrace::raise(marker),
        }
    }
}

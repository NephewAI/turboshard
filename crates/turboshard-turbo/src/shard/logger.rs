//! A turbo logger with a terminal sink, so that a shard prints its tasks'
//! output.

use std::sync::Arc;

use turborepo_log::Logger;
use turborepo_ui::{ColorConfig, TerminalSink};

/// # Terminal Logger
///
/// Turbo's logger, configured to write to the terminal.
#[derive(derive_more::Debug)]
pub struct TerminalLogger(#[debug(skip)] Logger);

impl Default for TerminalLogger {
    /// Creates a logger with one terminal sink.
    fn default() -> Self {
        let sink = Arc::new(TerminalSink::new(ColorConfig::infer(true)));
        Self(Logger::new(vec![Box::new(sink)]))
    }
}

impl TerminalLogger {
    /// # Install Terminal Logger
    ///
    /// Registers this logger as turbo's global logger. Only the first
    /// registration takes effect.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::TerminalLogger;
    ///
    /// TerminalLogger::default().install_globally();
    /// TerminalLogger::default().install_globally();
    /// assert!(turborepo_log::global_logger().is_some());
    /// ```
    pub fn install_globally(self) {
        turborepo_log::init(self.0).ok();
    }
}

#[cfg(test)]
mod logger_tests;

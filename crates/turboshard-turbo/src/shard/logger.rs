//! Turbo's logger with a terminal sink, so a shard prints its tasks' output.

use std::sync::Arc;

use turborepo_log::Logger;
use turborepo_ui::{ColorConfig, TerminalSink};

/// Turbo's logger, writing to the terminal.
#[derive(derive_more::Debug)]
pub struct TerminalLogger(#[debug(skip)] Logger);

impl Default for TerminalLogger {
    /// A logger with one terminal sink.
    fn default() -> Self {
        let sink = Arc::new(TerminalSink::new(ColorConfig::infer(true)));
        Self(Logger::new(vec![Box::new(sink)]))
    }
}

impl TerminalLogger {
    /// Registers this logger with turbo; only the first registration takes.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::terminal_logger::TerminalLogger;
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
mod tests;

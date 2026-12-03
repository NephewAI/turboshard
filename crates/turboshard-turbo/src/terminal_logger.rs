//! Turbo's logger with a terminal sink, so a shard prints its tasks' output.

use std::sync::Arc;

use turborepo_log::Logger;
use turborepo_ui::{ColorConfig, TerminalSink};

/// Turbo's logger, writing to the terminal.
pub struct TerminalLogger(Logger);

impl Default for TerminalLogger {
    /// A logger with one terminal sink.
    fn default() -> Self {
        let sink = Arc::new(TerminalSink::new(ColorConfig::infer(true)));
        Self(Logger::new(vec![Box::new(sink)]))
    }
}

impl std::fmt::Debug for TerminalLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TerminalLogger").finish_non_exhaustive()
    }
}

impl TerminalLogger {
    /// Registers this logger with turbo; only the first registration takes.
    pub fn install_globally(self) {
        turborepo_log::init(self.0).ok();
    }
}

#[cfg(test)]
mod tests;

//! Turbo's task output sinks, installed once beside the subscriber.

use std::sync::Arc;

use turborepo_log::Logger;
use turborepo_ui::{ColorConfig, TerminalSink};

/// Installs turbo's sinks, so a shard prints its tasks' output.
#[derive(Debug, Clone, Copy)]
pub struct TaskOutput;

impl TaskOutput {
    /// Registers the terminal sink with turbo's logger, for `with_hook`.
    pub fn install_sinks() {
        let sink = Arc::new(TerminalSink::new(ColorConfig::infer(true)));
        turborepo_log::init(Logger::new(vec![Box::new(sink)])).ok();
    }
}

#[cfg(test)]
mod tests;

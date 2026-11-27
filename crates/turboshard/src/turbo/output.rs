//! Turbo's task output sinks for the lean build, installed once beside the subscriber.

use std::sync::Arc;

use turborepo_log::Logger;
use turborepo_ui::{ColorConfig, TerminalSink};

/// Installs turbo's sinks, so a shard prints its tasks' output, grouped per task on GitHub.
#[derive(Debug, Clone, Copy)]
pub struct TaskOutput;

impl TaskOutput {
    /// Registers the terminal sink with turbo's logger, for `with_hook`.
    pub fn install() {
        let sink = Arc::new(TerminalSink::new(ColorConfig::infer(true)));
        turborepo_log::init(Logger::new(vec![Box::new(sink)])).ok();
    }
}

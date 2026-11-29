//! The binary's entry: environment, logging, one command.

use std::io::{self, Write};

use actions_rs::log::stop_commands_to;
use eyre::WrapErr as _;

use crate::commands::Command;
use crate::environment::Environment;
use crate::logging::{ANNOTATION_TARGET, Logging, Versions};

/// The process: what `main` runs.
#[derive(Debug, Clone, Copy)]
pub struct Entry;

impl Entry {
    /// Runs the command; a failure is annotated and printed, commands off.
    pub fn main() -> eyre::Result<()> {
        Self::start().inspect_err(|report| {
            tracing::error!(target: ANNOTATION_TARGET, "{report:#}");
            Self::stop_commands();
        })
    }

    /// Reads the environment once, sets up logging, runs a command.
    fn start() -> eyre::Result<()> {
        let environment =
            Environment::read().wrap_err("couldn't read the environment")?;
        Logging::new(&environment)
            .with_hook(turboshard_turbo::output::TaskOutput::install_sinks)
            .install()
            .wrap_err("couldn't set up logging")?;
        writeln!(io::stderr().lock(), "{}", Versions::current()).ok();
        Self::execute(&environment)
    }

    /// Reads the command and runs it on one async runtime.
    fn execute(environment: &Environment) -> eyre::Result<()> {
        let command = Command::from_inputs(environment)
            .wrap_err("couldn't read the action's inputs")?;
        let runtime = tokio::runtime::Runtime::new()
            .wrap_err("couldn't start the async runtime")?;
        runtime.block_on(command.dispatch(environment))
    }

    /// Stops workflow commands for the step, so the report starts none.
    fn stop_commands() {
        if let Ok(stopped) = stop_commands_to(io::stderr()) {
            std::mem::forget(stopped);
        }
    }
}

#[cfg(test)]
mod tests;

//! The binary's entry: environment, logging, one command.

use std::io::{self, Write};

use actions_rs::log::stop_commands_to;
use eyre::WrapErr as _;

use crate::commands::ChosenCommand;
use crate::environment::ProcessEnvironment;
use crate::logging::{ANNOTATION_TARGET, LoggingSetup, ProgramVersions};

/// The process: what `main` runs.
#[derive(Debug, Clone, Copy)]
pub struct ProcessEntry;

impl ProcessEntry {
    /// Runs the command; a failure is annotated and printed, commands off.
    pub fn main() -> eyre::Result<()> {
        Self::setup_logging_and_run().inspect_err(|report| {
            tracing::error!(target: ANNOTATION_TARGET, "{report:#}");
            Self::stop_commands();
        })
    }

    /// Reads the environment once, sets up logging, runs a command.
    fn setup_logging_and_run() -> eyre::Result<()> {
        let environment = ProcessEnvironment::read_once()
            .wrap_err("couldn't read the environment")?;
        LoggingSetup::new(&environment)
            .with_hook(turboshard_turbo::output::TaskOutput::install_sinks)
            .install_logging()
            .wrap_err("couldn't set up logging")?;
        writeln!(
            io::stderr().lock(),
            "{}",
            ProgramVersions::current_versions()
        )
        .ok();
        Self::run_command_on_runtime(&environment)
    }

    /// Reads the command and runs it on one async runtime.
    fn run_command_on_runtime(
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let command = ChosenCommand::from_inputs(environment)
            .wrap_err("couldn't read the action's inputs")?;
        let runtime = tokio::runtime::Runtime::new()
            .wrap_err("couldn't start the async runtime")?;
        runtime.block_on(command.run_command(environment))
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

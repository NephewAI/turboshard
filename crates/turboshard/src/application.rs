//! The action's application: the process state, one command.

use std::io::{self, Write};

use actions_rs::log::stop_commands_to;
use eyre::WrapErr as _;

use crate::commands::ChosenCommand;
use crate::environment::ProcessEnvironment;
use crate::logging::{ANNOTATION_TARGET, LoggingSetup, ProgramVersions};

/// The process once logging is up: it owns the captured environment.
#[derive(Debug, Clone)]
pub struct ActionApplication {
    /// The environment, read once at start.
    environment: ProcessEnvironment,
}

impl ActionApplication {
    /// Reads the environment, installs logging and prints the versions.
    pub fn from_process() -> eyre::Result<Self> {
        let environment = ProcessEnvironment::read_once()
            .wrap_err("couldn't read the environment")?;
        LoggingSetup::new(&environment)
            .with_hook(turboshard_turbo::output::TaskOutput::install_sinks)
            .install_logging()
            .wrap_err("couldn't set up logging")?;
        writeln!(io::stderr().lock(), "{}", ProgramVersions::from_binary())
            .ok();
        Ok(Self { environment })
    }

    /// Runs the chosen command; a failure is annotated, commands off.
    pub fn run_command(self) -> eyre::Result<()> {
        ChosenCommand::from_inputs(&self.environment)
            .wrap_err("couldn't read the action's inputs")
            .and_then(|command| {
                tokio::runtime::Runtime::new()
                    .wrap_err("couldn't start the async runtime")
                    .and_then(|runtime| {
                        runtime.block_on(command.run_command(&self.environment))
                    })
            })
            .inspect_err(|report| {
                tracing::error!(target: ANNOTATION_TARGET, "{report:#}");
                Self::stop_commands();
            })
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

//! The application type, which captures the process environment, installs
//! logging and runs the chosen command.

use std::io::{self, Write};

use actions_rs::log::stop_commands_to;
use eyre::WrapErr as _;
use turboshard_turbo::{LINKED_VERSION, TerminalLogger};

use crate::commands::ChosenCommand;
use crate::environment::ProcessEnvironment;
use crate::logging::{ANNOTATION_TARGET, LoggingSetup};

/// # Action Application
///
/// The running action once logging is installed. It owns the environment
/// captured at start and runs the single command that the action's inputs
/// select.
#[derive(Debug, Clone)]
pub struct ActionApplication {
    /// The process environment and arguments, captured once at start.
    environment: ProcessEnvironment,
}

impl ActionApplication {
    /// # Start From Process
    ///
    /// Captures the process environment, installs logging and the error report
    /// hook, and prints the program versions to stderr. It first makes `ring`
    /// the process's TLS provider, which the cache client needs. Fails when
    /// the environment cannot be read or a logger is already installed.
    pub fn from_process() -> eyre::Result<Self> {
        Self::install_crypto_provider();
        let environment = ProcessEnvironment::read_once()
            .wrap_err("couldn't read the environment")?;
        LoggingSetup::new(&environment)
            .install_logging()
            .wrap_err("couldn't set up logging")?;
        TerminalLogger::default().install_globally();
        writeln!(
            io::stderr().lock(),
            "turboshard {} (turbo {}, shared-walk)",
            env!("CARGO_PKG_VERSION"),
            LINKED_VERSION
        )
        .ok();
        Ok(Self { environment })
    }

    /// # Run Chosen Command
    ///
    /// Runs the command that the action's inputs select on a new async runtime.
    /// A failure becomes an error annotation on the run, and the returned
    /// report then prints without starting any further workflow command.
    pub fn run_command(self) -> eyre::Result<()> {
        ChosenCommand::try_from(&self.environment)
            .wrap_err("couldn't read the action's inputs")
            .and_then(|command| {
                tokio::runtime::Runtime::new()
                    .wrap_err("couldn't start the async runtime")
                    .and_then(|runtime| {
                        runtime.block_on(command.run_command(&self.environment))
                    })
            })
            .inspect_err(|report| {
                Self::annotate_then_stop(report, io::stderr());
            })
    }

    /// Makes `ring` the process-wide TLS provider; one that is already
    /// installed stays.
    fn install_crypto_provider() {
        rustls::crypto::ring::default_provider()
            .install_default()
            .ok();
    }

    /// Annotates the failure, then stops workflow commands so the printed
    /// report cannot start one.
    fn annotate_then_stop<W: Write>(report: &eyre::Report, stream: W) {
        tracing::error!(target: ANNOTATION_TARGET, "{report:#}");
        if let Ok(stopped) = stop_commands_to(stream) {
            std::mem::forget(stopped);
        }
    }
}

#[cfg(test)]
mod application_tests;

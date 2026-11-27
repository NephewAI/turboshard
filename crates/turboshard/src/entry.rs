//! The binary's entry: environment, logging, one command, one exit code.

use std::io::{self, Write};
use std::process::ExitCode;

use eyre::WrapErr;

use crate::commands::Command;
use crate::environment::Environment;
use crate::exit::Exit;
use crate::logging::{Logging, Versions};

/// The process: what `main` runs.
#[derive(Debug, Clone, Copy)]
pub struct Entry;

impl Entry {
    /// Runs the process and maps its result to an exit code.
    #[must_use]
    pub fn main() -> ExitCode {
        Self::start().unwrap_or_else(|report| Exit::report(&report))
    }

    /// Sets up reports, reads the environment once, installs logging, and runs the command.
    fn start() -> eyre::Result<ExitCode> {
        color_eyre::install()?;
        let environment =
            Environment::read().wrap_err("couldn't read the environment")?;
        Logging::new(&environment)
            .install()
            .wrap_err("couldn't set up logging")?;
        writeln!(io::stderr().lock(), "{}", Versions::current()).ok();
        Self::execute(&environment)
    }

    /// Reads the command and runs it on one multi-thread runtime.
    fn execute(environment: &Environment) -> eyre::Result<ExitCode> {
        let command = Command::from_inputs(environment)
            .wrap_err("couldn't read the action's inputs")?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async { command.run(environment) })
    }
}

#[cfg(test)]
mod tests;

//! The binary's entry: environment, logging, one command, one exit code.

use std::io::{self, Write};
use std::process::ExitCode;

use crate::commands::Command;
use crate::environment::Environment;
use crate::exit::{Context, Exit, Failure, Logs};
use crate::logging::{Defused, Logging, Versions};

/// The process: what `main` runs.
#[derive(Debug, Clone, Copy)]
pub struct Entry;

impl Entry {
    /// Runs the process and maps its result to an exit code.
    #[must_use]
    pub fn main() -> ExitCode {
        Exit::install_panic_hook();
        Self::start()
            .unwrap_or_else(|failure| Exit::report(&failure, Logs::now()))
    }

    /// Reads the environment once, installs logging and reports, and runs the command.
    fn start() -> Result<ExitCode, Failure> {
        let environment =
            Environment::read().context("couldn't read the environment")?;
        Logging::new(&environment)
            .with_hook(crate::turbo::output::TaskOutput::install)
            .install()
            .context("couldn't set up logging")?;
        let mut stderr = Defused::new(io::stderr().lock());
        writeln!(stderr, "{}", Versions::current()).ok();
        drop(stderr);
        Self::execute(&environment)
    }

    /// Reads the command and runs it, after any fault the tests injected.
    fn execute(environment: &Environment) -> Result<ExitCode, Failure> {
        environment.fault.inject();
        let command = Command::from_inputs(environment)
            .context("couldn't read the action's inputs")?;
        command.run(environment)
    }
}

#[cfg(test)]
mod tests;

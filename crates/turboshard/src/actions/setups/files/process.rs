//! A process to run for a step.

use std::path::PathBuf;

use tokio::process::Command;

use super::super::context::ProcessEnv;
use super::super::failure::RunError;
use crate::environment::Reason;

/// How a process ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Finish {
    /// Exit status zero.
    Passed,
    /// Anything else, as text.
    Failed(Reason),
}

/// A process to run for a step.
#[derive(Debug)]
pub(crate) struct Process {
    /// The program and its arguments.
    pub(crate) argv: Vec<String>,
    /// Where it runs.
    pub(crate) directory: PathBuf,
    /// Its whole environment.
    pub(crate) env: ProcessEnv,
}

impl Process {
    /// The command, with only the environment given.
    pub(super) fn command(&self) -> Result<Command, RunError> {
        let (program, args) =
            self.argv.split_first().ok_or_else(|| RunError::Io {
                what: Reason::from("run"),
                source: std::io::Error::other("an empty command"),
            })?;
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.directory)
            .env_clear()
            .envs(self.env.iter().map(|(k, v)| (k.as_ref(), v.as_ref())));
        Ok(command)
    }
}

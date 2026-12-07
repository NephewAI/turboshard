//! This module holds the description of a process that runs for a step.

use std::path::PathBuf;

use tokio::process::Command;

use crate::contexts::ProcessEnv;

/// A process to run for a step.
#[derive(Debug)]
pub(crate) struct ProcessSpec {
    /// The program followed by its arguments.
    pub(crate) argv: Vec<String>,
    /// The directory where the process runs.
    pub(crate) directory: PathBuf,
    /// The whole environment of the process.
    pub(crate) env: ProcessEnv,
}

impl From<&ProcessSpec> for Command {
    /// Builds the command, which gets only the environment given and nothing
    /// inherited.
    fn from(process: &ProcessSpec) -> Self {
        let program = process.argv.first().map_or("", String::as_str);
        let mut command = Self::new(program);
        command
            .args(process.argv.iter().skip(1))
            .current_dir(&process.directory)
            .env_clear()
            .envs(process.env.iter().map(|(k, v)| (k.0.as_str(), v.as_str())));
        command
    }
}

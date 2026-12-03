//! A process to run for a step.

use std::path::PathBuf;

use tokio::process::Command;

use super::super::setup_contexts::ProcessEnv;

/// How a process ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProcessExit {
    /// Exit status zero.
    Passed,
    /// Anything else, as text.
    Failed(String),
}

/// A process to run for a step.
#[derive(Debug)]
pub(crate) struct ProcessSpec {
    /// The program and its arguments.
    pub(crate) argv: Vec<String>,
    /// Where it runs.
    pub(crate) directory: PathBuf,
    /// Its whole environment.
    pub(crate) env: ProcessEnv,
}

impl From<&ProcessSpec> for Command {
    /// The command, with only the environment given.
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

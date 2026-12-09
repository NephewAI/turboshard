//! This module holds the runner as the `runner` context reads it.

use std::path::{Path, PathBuf};

use bolero_generator::TypeGenerator;
use serde_json::{Value, json};

use crate::SetupError;

/// # Runner Debug Flag
///
/// Whether the job was re-run with debug logging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerDebug {
    /// The `RUNNER_DEBUG` variable is `1`.
    On,
    /// The `RUNNER_DEBUG` variable is anything else or not set.
    Off,
}

/// # Runner Context
///
/// The runner, as read from the `RUNNER_*` variables. A field is `None` when
/// its variable is not set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerContext {
    /// The `RUNNER_OS` variable.
    pub os: Option<String>,
    /// The `RUNNER_ARCH` variable.
    pub arch: Option<String>,
    /// The `RUNNER_TEMP` variable, the directory for temporary files.
    pub temp: Option<PathBuf>,
    /// The `RUNNER_TOOL_CACHE` variable, the directory of the tool cache.
    pub tool_cache: Option<PathBuf>,
    /// The `RUNNER_NAME` variable.
    pub name: Option<String>,
    /// The `RUNNER_DEBUG` variable.
    pub debug: RunnerDebug,
}

impl RunnerContext {
    /// Returns the directory where steps keep their files, which is the temp
    /// directory of the runner.
    pub(crate) fn temp_dir(&self) -> Result<&Path, SetupError> {
        self.temp.as_deref().ok_or(SetupError::NoRunnerTemp)
    }
}

impl From<&RunnerContext> for Value {
    /// Builds the `runner` context value.
    fn from(runner: &RunnerContext) -> Self {
        let shown = |path: &Option<PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        json!({
            "os": runner.os,
            "arch": runner.arch,
            "name": runner.name,
            "temp": shown(&runner.temp),
            "tool_cache": shown(&runner.tool_cache),
        })
    }
}

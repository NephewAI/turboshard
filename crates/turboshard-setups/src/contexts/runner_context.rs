//! This module holds the runner as the `runner` context reads it.

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use serde_json::{Value, json};

/// # Runner Value Error
///
/// A runner variable whose value is none of the ones that GitHub sets.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct RunnerValueError(&'static str);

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

/// # Runner Operating System
///
/// The operating system of the runner, from the `RUNNER_OS` variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerOs {
    /// The `Linux` value.
    Linux,
    /// The `Windows` value.
    Windows,
    /// The `macOS` value.
    MacOs,
}

/// # Runner Architecture
///
/// The architecture of the runner, from the `RUNNER_ARCH` variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerArch {
    /// The `X86` value.
    X86,
    /// The `X64` value.
    X64,
    /// The `ARM` value.
    Arm,
    /// The `ARM64` value.
    Arm64,
}

/// # Runner Context
///
/// The runner, as read from the `RUNNER_*` variables. A field is `None` when
/// its variable is not set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerContext {
    /// The `RUNNER_OS` variable.
    pub os: Option<RunnerOs>,
    /// The `RUNNER_ARCH` variable.
    pub arch: Option<RunnerArch>,
    /// The `RUNNER_TEMP` variable, the directory for temporary files.
    pub temp: Option<PathBuf>,
    /// The `RUNNER_TOOL_CACHE` variable, the directory of the tool cache.
    pub tool_cache: Option<PathBuf>,
    /// The `RUNNER_NAME` variable.
    pub name: Option<String>,
    /// The `RUNNER_DEBUG` variable.
    pub debug: RunnerDebug,
}

impl fmt::Display for RunnerOs {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Linux => "Linux",
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
        })
    }
}

impl fmt::Display for RunnerArch {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::X86 => "X86",
            Self::X64 => "X64",
            Self::Arm => "ARM",
            Self::Arm64 => "ARM64",
        })
    }
}

impl FromStr for RunnerOs {
    type Err = RunnerValueError;

    fn from_str(text: &str) -> Result<Self, RunnerValueError> {
        match text {
            "Linux" => Ok(Self::Linux),
            "Windows" => Ok(Self::Windows),
            "macOS" => Ok(Self::MacOs),
            _ => Err(RunnerValueError("Linux, Windows or macOS")),
        }
    }
}

impl FromStr for RunnerArch {
    type Err = RunnerValueError;

    fn from_str(text: &str) -> Result<Self, RunnerValueError> {
        match text {
            "X86" => Ok(Self::X86),
            "X64" => Ok(Self::X64),
            "ARM" => Ok(Self::Arm),
            "ARM64" => Ok(Self::Arm64),
            _ => Err(RunnerValueError("X86, X64, ARM or ARM64")),
        }
    }
}

impl From<&RunnerContext> for Value {
    /// Builds the `runner` context value.
    fn from(runner: &RunnerContext) -> Self {
        let shown = |path: &Option<PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        json!({
            "os": runner.os.map(|os| os.to_string()),
            "arch": runner.arch.map(|arch| arch.to_string()),
            "name": runner.name,
            "temp": shown(&runner.temp),
            "tool_cache": shown(&runner.tool_cache),
        })
    }
}

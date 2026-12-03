//! The runner, as the `runner` context reads it.

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use serde_json::{Value, json};

/// A runner value that is none of the ones GitHub sets.
#[derive(Debug, thiserror::Error)]
#[error("expected {0}")]
pub struct RunnerValueError(&'static str);

/// Whether the job was re-run with debug logging.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerDebug {
    /// `RUNNER_DEBUG` is `1`.
    On,
    /// Anything else.
    Off,
}

/// The runner's operating system, from `RUNNER_OS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerOs {
    /// `Linux`.
    Linux,
    /// `Windows`.
    Windows,
    /// `macOS`.
    MacOs,
}

/// The runner's architecture, from `RUNNER_ARCH`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RunnerArch {
    /// `X86`.
    X86,
    /// `X64`.
    X64,
    /// `ARM`.
    Arm,
    /// `ARM64`.
    Arm64,
}

/// The runner, from the `RUNNER_*` variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunnerContext {
    /// `RUNNER_OS`.
    pub os: Option<RunnerOs>,
    /// `RUNNER_ARCH`.
    pub arch: Option<RunnerArch>,
    /// `RUNNER_TEMP`.
    pub temp: Option<PathBuf>,
    /// `RUNNER_TOOL_CACHE`.
    pub tool_cache: Option<PathBuf>,
    /// `RUNNER_NAME`.
    pub name: Option<String>,
    /// `RUNNER_DEBUG`.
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
    /// The `runner` context.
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

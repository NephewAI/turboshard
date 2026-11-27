//! The runner, from the `RUNNER_*` variables.

use std::path::PathBuf;
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::var::Var;
use super::vars::Vars;
use super::{EnvironmentError, Expected, RunnerName};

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
    pub name: Option<RunnerName>,
    /// `RUNNER_DEBUG`.
    pub debug: RunnerDebug,
}

impl FromStr for RunnerOs {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "Linux" => Ok(Self::Linux),
            "Windows" => Ok(Self::Windows),
            "macOS" => Ok(Self::MacOs),
            _ => Err(Expected("Linux, Windows or macOS")),
        }
    }
}

impl FromStr for RunnerArch {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text {
            "X86" => Ok(Self::X86),
            "X64" => Ok(Self::X64),
            "ARM" => Ok(Self::Arm),
            "ARM64" => Ok(Self::Arm64),
            _ => Err(Expected("X86, X64, ARM or ARM64")),
        }
    }
}

impl RunnerContext {
    /// The runner from the `RUNNER_*` variables.
    pub(super) fn from_vars(vars: &Vars) -> Result<Self, EnvironmentError> {
        let debug = vars
            .get(Var::RUNNER_DEBUG)
            .is_some_and(|v| v.as_ref().trim().parse::<u8>() == Ok(1));
        Ok(Self {
            os: vars.parsed(Var::RUNNER_OS)?,
            arch: vars.parsed(Var::RUNNER_ARCH)?,
            temp: vars.path(Var::RUNNER_TEMP),
            tool_cache: vars.path(Var::RUNNER_TOOL_CACHE),
            name: vars.text(Var::RUNNER_NAME),
            debug: if debug {
                RunnerDebug::On
            } else {
                RunnerDebug::Off
            },
        })
    }
}

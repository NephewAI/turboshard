//! How chatty turboshard is on stderr.

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;
use turboshard_setups::RunnerDebug;

use super::{EnvironmentError, ExpectedValueError};

/// How chatty turboshard is on stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub enum LogLevel {
    /// Errors only.
    Error,
    /// Warnings and errors, the default.
    Warn,
    /// Progress lines too.
    Info,
    /// Diagnosis, the level under `RUNNER_DEBUG`.
    Debug,
    /// Everything.
    Trace,
}

impl LogLevel {
    /// `TURBOSHARD_LOG`, else debug under `RUNNER_DEBUG`, else warn.
    pub(super) fn read_from_vars(
        vars: &CapturedVars,
        debug: RunnerDebug,
    ) -> Result<Self, EnvironmentError> {
        let fallback = match debug {
            RunnerDebug::On => Self::Debug,
            RunnerDebug::Off => Self::Warn,
        };
        Ok(vars.read_parsed(KnownVar::LOG)?.unwrap_or(fallback))
    }
}

impl FromStr for LogLevel {
    type Err = ExpectedValueError;

    fn from_str(text: &str) -> Result<Self, ExpectedValueError> {
        match text.to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(ExpectedValueError("error, warn, info, debug or trace")),
        }
    }
}

#[cfg(test)]
mod tests;

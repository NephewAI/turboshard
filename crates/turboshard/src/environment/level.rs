//! How chatty turboshard is on stderr.

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use super::var::Var;
use super::vars::Vars;
use turboshard_setups::RunnerDebug;

use super::{EnvironmentError, Expected};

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
    pub(super) fn read(
        vars: &Vars,
        debug: RunnerDebug,
    ) -> Result<Self, EnvironmentError> {
        let fallback = match debug {
            RunnerDebug::On => Self::Debug,
            RunnerDebug::Off => Self::Warn,
        };
        Ok(vars.parsed(Var::LOG)?.unwrap_or(fallback))
    }
}

impl FromStr for LogLevel {
    type Err = Expected;

    fn from_str(text: &str) -> Result<Self, Expected> {
        match text.to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(Expected("error, warn, info, debug or trace")),
        }
    }
}

#[cfg(test)]
mod tests;

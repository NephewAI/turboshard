//! Setup problems, each with its place in the config.

use std::fmt;

use super::config_place::find_error_place;
use turboshard_config::LoadedConfig;
use turboshard_setups::protocol::SourcePlace;
use turboshard_setups::{CheckError, CheckErrors};

/// One setup problem and where the config has the setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedCheckError {
    /// The config's file, line and column.
    pub at: SourcePlace,
    /// The problem.
    pub error: CheckError,
}

/// Every setup problem, each at its place in the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub struct LocatedCheckErrors(pub Vec<LocatedCheckError>);

impl fmt::Display for LocatedCheckErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lines: Vec<String> =
            self.0.iter().map(ToString::to_string).collect();
        f.write_str(&lines.join("\n"))
    }
}

impl fmt::Display for LocatedCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, at {}", self.error, self.at)
    }
}

impl LocatedCheckErrors {
    /// The problems, each placed at its capability in the config's file.
    pub(super) fn from_config_errors(
        loaded: &LoadedConfig,
        errors: CheckErrors,
    ) -> Self {
        let place = |error: CheckError| LocatedCheckError {
            at: find_error_place(loaded, &error),
            error,
        };
        Self(errors.0.into_iter().map(place).collect())
    }
}

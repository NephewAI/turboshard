//! Setup problems, each with its place in the config.

use std::sync::Arc;

use super::config_place::find_error_place;
use miette::{Diagnostic, NamedSource, SourceSpan};
use turboshard_config::LoadedConfig;
use turboshard_setups::{CheckError, CheckErrors};

/// One setup problem and where the config has the setup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("{error}")]
pub struct LocatedCheckError {
    /// The config file.
    #[source_code]
    pub src: NamedSource<Arc<str>>,
    /// Where the config has the setup.
    #[label("this setup")]
    pub at: SourceSpan,
    /// The problem.
    pub error: CheckError,
}

/// Every setup problem, each at its place in the config.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("{} setup problems in the config", problems.len())]
pub struct LocatedCheckErrors {
    /// The problems.
    #[related]
    pub problems: Vec<LocatedCheckError>,
}

impl LocatedCheckErrors {
    /// The problems, each placed at its capability in the config's file.
    pub(super) fn from_config_errors(
        loaded: &LoadedConfig,
        errors: CheckErrors,
    ) -> Self {
        let place = |error: CheckError| LocatedCheckError {
            src: loaded.source.to_named_source(),
            at: find_error_place(loaded, &error),
            error,
        };
        Self {
            problems: errors.0.into_iter().map(place).collect(),
        }
    }
}

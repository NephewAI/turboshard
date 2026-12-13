//! The setup check errors, each carrying the config source and the position of
//! its setup.

use std::sync::Arc;

use super::config_place::{SetupSection, find_error_place};
use miette::{Diagnostic, NamedSource, SourceSpan};
use turboshard_config::LoadedConfig;
use turboshard_setups::{CheckError, CheckErrors};

/// # Located Setup Problem
///
/// One setup problem together with the config source and the position of the
/// setup inside it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("{error}")]
pub struct LocatedCheckError {
    /// The config file with its name and text.
    #[source_code]
    pub src: NamedSource<Arc<str>>,
    /// The span of the setup in the config file.
    #[label("this setup")]
    pub at: SourceSpan,
    /// The problem found in the setup.
    pub error: CheckError,
}

/// # Located Setup Problems
///
/// Every setup problem of the config, each at its place in the config file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Diagnostic)]
#[error("{} setup problems in the config", problems.len())]
pub struct LocatedCheckErrors {
    /// The located problems, one per setup problem.
    #[related]
    pub problems: Vec<LocatedCheckError>,
}

impl LocatedCheckErrors {
    /// Places each problem at its setup in the config file.
    pub(super) fn from_config_errors(
        loaded: &LoadedConfig,
        errors: CheckErrors,
        section: SetupSection,
    ) -> Self {
        let place = |error: CheckError| LocatedCheckError {
            src: loaded.source.to_named_source(),
            at: find_error_place(loaded, &error, section),
            error,
        };
        Self {
            problems: errors.0.into_iter().map(place).collect(),
        }
    }
}

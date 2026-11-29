//! The config file couldn't be used.

use std::io;

use turboshard_plan::{CommaList, ProfileName};

use super::guess::DidYouMean;
use super::problems::ConfigProblems;
use super::said::SerdeMessage;
use crate::place::{SourceColumn, SourceLine, SourcePlace};
use crate::resolve::{PlaceSide, SourceLocator};
use crate::span::KeyPath;

/// The config file couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file couldn't be read.
    #[error("couldn't read {path}: {source}")]
    Read {
        /// The file.
        path: String,
        /// What the system said.
        source: io::Error,
    },
    /// The YAML doesn't parse, or a key or value has the wrong shape.
    #[error("{message}, at {at}")]
    Syntax {
        /// What is wrong.
        message: String,
        /// Where.
        at: SourcePlace,
        /// What to change, when we can tell.
        fix: Option<String>,
    },
    /// Names that point at nothing.
    #[error("{0}")]
    Unresolved(ConfigProblems),
    /// The `profile` input names no profile.
    #[error("profile `{name}` isn't in the config")]
    UnknownProfile {
        /// The name.
        name: ProfileName,
        /// The closest profile.
        near: Option<ProfileName>,
        /// Every profile there is.
        known: CommaList<ProfileName>,
    },
}

impl ConfigError {
    /// What to change, as advice for the report.
    #[must_use]
    pub fn suggested_fix(&self) -> Option<String> {
        match self {
            Self::Read { .. } => None,
            Self::Syntax { fix, .. } => fix.clone(),
            Self::Unresolved(ConfigProblems(problems)) => {
                let lines: Vec<String> = problems
                    .iter()
                    .map(|each| each.suggestion_text().as_str().to_owned())
                    .collect();
                (!problems.is_empty()).then(|| lines.join("\n"))
            }
            Self::UnknownProfile { near, known, .. } => {
                let guess = DidYouMean(near);
                Some(format!("{guess}Profiles: {known}"))
            }
        }
    }

    /// Where in the file the error is, if it is at a place.
    #[must_use]
    pub fn source_place(&self) -> Option<SourcePlace> {
        match self {
            Self::Syntax { at, .. } => Some(at.clone()),
            Self::Unresolved(ConfigProblems(problems)) => {
                problems.first().map(|first| first.at.clone())
            }
            Self::Read { .. } | Self::UnknownProfile { .. } => None,
        }
    }

    /// A problem at a 1-based line and a 0-based column, as the file's error.
    pub(crate) fn at_marker(
        path: &str,
        line: usize,
        column: usize,
        message: &str,
    ) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self::Syntax {
            message: String::from(message),
            at: SourcePlace {
                file: path.to_owned(),
                line: SourceLine(count(line)),
                column: SourceColumn(count(column).saturating_add(1)),
            },
            fix: None,
        }
    }

    /// A value of the wrong shape: at its key, with serde's reason.
    pub(crate) fn build_shape_error(
        at: &SourceLocator<'_>,
        error: &serde_path_to_error::Error<serde_yaml_ng::Error>,
    ) -> Self {
        let path = KeyPath::from(error.path());
        let said = SerdeMessage::read_message(&error.inner().to_string());
        let place = at.place_path(&path, PlaceSide::Key);
        let message = if path.last_key().is_some() {
            format!("{path}: {}", said.message)
        } else {
            said.message.as_str().to_owned()
        };
        Self::Syntax {
            fix: said.suggestion_text(),
            message,
            at: place,
        }
    }
}

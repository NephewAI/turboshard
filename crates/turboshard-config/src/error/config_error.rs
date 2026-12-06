//! The config file couldn't be used.

use std::io;

use itertools::Itertools;
use saphyr_parser::ScanError;
use turboshard_plan::ProfileName;

use super::did_you_mean::DidYouMean;
use super::serde_message::SerdeMessage;
use super::unknown_names::UnknownNames;
use crate::source_locator::{PlaceSide, SourceLocator};
use crate::source_place::{SourceColumn, SourceLine, SourcePlace};
use crate::span::KeyPath;

/// The config file couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file couldn't be read.
    #[error("couldn't read {path}")]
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
    Unresolved(UnknownNames),
    /// The `profile` input names no profile.
    #[error("profile `{name}` isn't in the config")]
    UnknownProfile {
        /// The name.
        name: ProfileName,
        /// The closest profile.
        near: Option<ProfileName>,
        /// Every profile there is.
        known: Vec<ProfileName>,
    },
}

impl ConfigError {
    /// What to change, as advice for the report.
    #[must_use]
    pub fn suggested_fix(&self) -> Option<String> {
        match self {
            Self::Read { .. } => None,
            Self::Syntax { fix, .. } => fix.clone(),
            Self::Unresolved(UnknownNames(unknown)) => {
                let lines: Vec<String> = unknown
                    .iter()
                    .map(|each| each.suggestion_text().as_str().to_owned())
                    .collect();
                (!unknown.is_empty()).then(|| lines.join("\n"))
            }
            Self::UnknownProfile { near, known, .. } => {
                let guess = DidYouMean(near);
                Some(format!("{guess}Profiles: {}", known.iter().join(", ")))
            }
        }
    }

    /// Where in the file the error is, if it is at a place.
    #[must_use]
    pub fn source_place(&self) -> Option<SourcePlace> {
        match self {
            Self::Syntax { at, .. } => Some(at.clone()),
            Self::Unresolved(UnknownNames(unknown)) => {
                unknown.first().map(|first| first.at.clone())
            }
            Self::Read { .. } | Self::UnknownProfile { .. } => None,
        }
    }

    /// A YAML scan error, as the file's error.
    pub(crate) fn from_scan_error(path: &str, error: &ScanError) -> Self {
        Self::Syntax {
            message: error.info().to_owned(),
            at: SourcePlace {
                file: path.to_owned(),
                line: SourceLine::from_zero_based(
                    error.marker().line().saturating_sub(1),
                ),
                column: SourceColumn::from_zero_based(error.marker().col()),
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
        let said = SerdeMessage::from(error.inner().to_string().as_str());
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

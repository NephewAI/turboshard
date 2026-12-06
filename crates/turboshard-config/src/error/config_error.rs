//! The config file couldn't be used.

use std::io;
use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use turboshard_plan::ProfileName;

use super::serde_message::SerdeMessage;
use super::unknown_name::UnknownNameError;
use crate::config_source::{ConfigSource, KeyPath};

/// The config file couldn't be used.
#[derive(Debug, thiserror::Error, Diagnostic)]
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
    #[error("{message}")]
    Syntax {
        /// What is wrong.
        message: String,
        /// The config file.
        #[source_code]
        src: NamedSource<Arc<str>>,
        /// Where.
        #[label]
        at: SourceSpan,
        /// What to change, when we can tell.
        #[help]
        fix: Option<String>,
    },
    /// Names that point at nothing.
    #[error("{}", describe_unresolved(problems.len()))]
    Unresolved {
        /// Each name, with where it is written.
        #[related]
        problems: Vec<UnknownNameError>,
    },
    /// The `profile` input names no profile.
    #[error("profile `{name}` isn't in the config")]
    UnknownProfile {
        /// The name.
        name: ProfileName,
        /// The closest profile, and every profile there is.
        #[help]
        help: String,
    },
}

/// The header over the names that point at nothing, counted right.
fn describe_unresolved(count: usize) -> String {
    let (noun, verb) = if count == 1 {
        ("name", "points")
    } else {
        ("names", "point")
    };
    format!("{count} {noun} in the config {verb} at nothing")
}

impl ConfigError {
    /// A value of the wrong shape: at its key, with serde's reason.
    pub(crate) fn build_shape_error(
        source: &ConfigSource,
        error: &serde_path_to_error::Error<serde_yaml_ng::Error>,
    ) -> Self {
        let path = KeyPath::from(error.path());
        let said = SerdeMessage::from(error.inner().to_string().as_str());
        let at = source.key_span_at(&path);
        let suggestion = said.suggestion_text();
        let message = if path == KeyPath::from_root() {
            said.message
        } else {
            format!("{path}: {}", said.message)
        };
        source.build_syntax_error(message, at, suggestion)
    }
}

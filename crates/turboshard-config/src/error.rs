//! Everything that can be wrong with the config file, with where and the fix.

use std::io;
use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use turboshard_plan::ProfileName;

mod action_ref;
pub(crate) mod misspelt;
mod serde_message;
mod unknown_name;

use self::serde_message::SerdeMessage;
use crate::resolve::source::{ConfigSource, KeyPath};

pub use action_ref::ActionRefError;
pub use unknown_name::{NameKind, UnknownNameError};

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
    /// A capability with neither `host` nor `steps`.
    #[error(
        "a capability needs `host: true` or `steps`, and has neither; \
         add `steps:`, or mark it `host: true`"
    )]
    CapabilityWithoutKind,
    /// A capability with both.
    #[error(
        "a capability is exactly one of `host: true` and `steps`, \
         and has both; keep one"
    )]
    CapabilityWithBothKinds,
    /// A host with setup keys.
    #[error(
        "`host: true` takes no `after` or `setup-seconds`; \
         remove them, or use `steps`"
    )]
    HostWithSetupKeys,
    /// Steps with none listed.
    #[error("`steps` is empty; list a step, or use `host: true`")]
    NoSteps,
    /// `post` without `steps`.
    #[error("`post` needs `steps`; list the steps, or remove `post`")]
    PostWithoutSteps,
    /// A step with neither `uses` nor `run`.
    #[error("a step has neither `uses` nor `run`; give it one")]
    NeitherUsesNorRun,
    /// A step with both.
    #[error("a step has both `uses` and `run`; a step is one or the other")]
    BothUsesAndRun,
    /// `with` on a script.
    #[error(
        "`with` belongs to a `uses` step; put the values in `env` or remove it"
    )]
    WithOnRun,
    /// `shell` on an action.
    #[error("`shell` belongs to a `run` step; remove it")]
    ShellOnUses,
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
        let message = if path == KeyPath::default() {
            said.message
        } else {
            format!("{path}: {}", said.message)
        };
        source.build_syntax_error(message, at, suggestion)
    }
}

#[cfg(test)]
mod tests;

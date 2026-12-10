//! The error type for a config file that cannot be used, with the position of
//! the problem and a suggested fix.

use std::io;
use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use turboshard_plan::ProfileName;

mod action_ref;
pub(crate) mod misspelt;
mod shape_message;
mod unknown_name;

use self::shape_message::ShapeMessage;
use crate::resolve::source::{ConfigSource, KeyPath};

pub use action_ref::ActionRefError;
pub use unknown_name::{NameKind, UnknownNameError};

/// # Config File Error
///
/// The reasons a config file cannot be used. It may be unreadable, malformed,
/// name things it does not define, or break a rule.
#[derive(Debug, thiserror::Error, Diagnostic)]
pub enum ConfigError {
    /// The file could not be read from disk.
    #[error("couldn't read {path}")]
    Read {
        /// The path of the file, relative to the repository root.
        path: String,
        /// The error that the operating system reported.
        source: io::Error,
    },
    /// The YAML does not parse, or a key or value has the wrong shape.
    #[error("{message}")]
    Syntax {
        /// The description of what is wrong.
        message: String,
        /// The config file name and text.
        #[source_code]
        src: NamedSource<Arc<str>>,
        /// The place in the file where the problem is.
        #[label]
        at: SourceSpan,
        /// The suggested change; `None` when no fix can be inferred.
        #[help]
        fix: Option<String>,
    },
    /// One or more names that point at nothing.
    #[error("{}", describe_unresolved(problems.len()))]
    Unresolved {
        /// Each unknown name, with the place where it is written.
        #[related]
        problems: Vec<UnknownNameError>,
    },
    /// The `profile` input names a profile that the config does not define.
    #[error("profile `{name}` isn't in the config")]
    UnknownProfile {
        /// The profile name that the input gave.
        name: ProfileName,
        /// The closest profile name, followed by every profile name the config
        /// defines.
        #[help]
        help: String,
    },
    /// A capability has neither `host` nor `steps`.
    #[error(
        "a capability needs `host: true` or `steps`, and has neither; \
         add `steps:`, or mark it `host: true`"
    )]
    CapabilityWithoutKind,
    /// A capability has both `host` and `steps`.
    #[error(
        "a capability is exactly one of `host: true` and `steps`, \
         and has both; keep one"
    )]
    CapabilityWithBothKinds,
    /// A host capability has `after` or `setup-seconds`, which only steps take.
    #[error(
        "`host: true` takes no `after` or `setup-seconds`; \
         remove them, or use `steps`"
    )]
    HostWithSetupKeys,
    /// A capability has a `steps` list with no step in it.
    #[error("`steps` is empty; list a step, or use `host: true`")]
    NoSteps,
    /// A capability has `post` but no `steps`.
    #[error("`post` needs `steps`; list the steps, or remove `post`")]
    PostWithoutSteps,
    /// A step has neither `uses` nor `run`.
    #[error("a step has neither `uses` nor `run`; give it one")]
    NeitherUsesNorRun,
    /// A step has both `uses` and `run`.
    #[error("a step has both `uses` and `run`; a step is one or the other")]
    BothUsesAndRun,
    /// A `run` step has `with`, which only a `uses` step takes.
    #[error(
        "`with` belongs to a `uses` step; put the values in `env` or remove it"
    )]
    WithOnRun,
    /// A step has more than one of `wait`, `wait-all` and `cancel`.
    #[error(
        "a step has more than one of `wait`, `wait-all` and `cancel`; \
         a step does one of them"
    )]
    SeveralControlKeys,
    /// A `wait`, `wait-all` or `cancel` step also has `uses` or `run`.
    #[error(
        "`wait`, `wait-all` and `cancel` steps do no work; remove `uses` \
         or `run`"
    )]
    ControlWithWork,
    /// A `wait`, `wait-all`, `cancel` or `parallel` step has an unlisted key.
    #[error("`{key}` isn't allowed on a `{step}` step")]
    StepKeyRefused {
        /// The key that the step cannot take.
        key: String,
        /// The key that names the kind of the step.
        step: &'static str,
    },
    /// A `parallel` list holds a step that is not a `run` or `uses` step.
    #[error("a `parallel` list takes only `run` and `uses` steps")]
    ParallelItem,
    /// A `uses` step has `shell`, which only a `run` step takes.
    #[error("`shell` belongs to a `run` step; remove it")]
    ShellOnUses,
}

/// Builds the error header for the count of names that point at nothing, in the
/// right plural form.
fn describe_unresolved(count: usize) -> String {
    let (noun, verb) = if count == 1 {
        ("name", "points")
    } else {
        ("names", "point")
    };
    format!("{count} {noun} in the config {verb} at nothing")
}

impl ConfigError {
    /// Builds the error for a value of the wrong shape, placed at its key and
    /// carrying serde's reason.
    pub(crate) fn build_shape_error(
        source: &ConfigSource,
        path: Option<&serde_path_to_error::Path>,
        error: &serde_saphyr::Error,
    ) -> Self {
        let path = path.map(KeyPath::from).unwrap_or_default();
        let said = ShapeMessage::from(error);
        let at = source.key_span_at(&path);
        let message = if path == KeyPath::default() {
            said.message
        } else {
            format!("{path}: {}", said.message)
        };
        source.build_syntax_error(message, at, said.suggestion)
    }
}

#[cfg(test)]
mod error_tests;

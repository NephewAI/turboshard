//! The diagnostic error for a tag that the planner refused, with its
//! `turbo.json` position.

use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;
use turboshard_plan::PlanError;

/// # Refused Tag Error
///
/// A task tag that names nothing the config has, with the place in `turbo.json`
/// where it is written.
#[derive(Debug, Error, Diagnostic)]
#[error("{error}")]
pub struct RefusedTagError {
    /// The error the planner raised.
    pub error: PlanError,
    /// The `turbo.json` that holds the tag, or `None` when it was not found.
    #[source_code]
    pub src: Option<NamedSource<Arc<str>>>,
    /// The span of the tag literal in that file, or `None` when it was not
    /// found.
    #[label("this tag")]
    pub at: Option<SourceSpan>,
    /// A "did you mean" suggestion with the closest known name, or `None` when
    /// no name is close.
    #[help]
    pub help: Option<String>,
}

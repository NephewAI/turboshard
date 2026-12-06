//! A tag the planner refused, with where it is written.

use std::sync::Arc;

use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;
use turboshard_plan::PlanError;

/// A tag that names nothing the config has, and where its turbo.json has it.
#[derive(Debug, Error, Diagnostic)]
#[error("{error}")]
pub struct RefusedTagError {
    /// What the planner said.
    pub error: PlanError,
    /// The turbo.json that has the tag, when it was found.
    #[source_code]
    pub src: Option<NamedSource<Arc<str>>>,
    /// The tag's literal in it.
    #[label("this tag")]
    pub at: Option<SourceSpan>,
    /// The closest known name, as a suggestion.
    #[help]
    pub help: Option<String>,
}

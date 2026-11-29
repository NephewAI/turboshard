//! Why `plan` fails.

mod tagged;

use std::io;

use turbopath::PathError;
use turboshard_plan::{CommaList, PlanError, TemplateVariable};

use super::setups::SetupProblems;
use crate::actions::protocol::ProtocolError;
use crate::config::ConfigError;
use crate::turbo::graph::GraphError;
use crate::turbo::version::VersionError;

pub use self::tagged::TagProblem;

/// Why the plan failed.
#[derive(Debug, thiserror::Error)]
pub enum PlanFailure {
    /// The run has no checkout to plan.
    #[error(
        "the workspace isn't known: GITHUB_WORKSPACE is unset; run turboshard \
         in a step after the checkout"
    )]
    NoWorkspace,
    /// The workspace path isn't absolute.
    #[error("the workspace path can't be used: {0}")]
    Workspace(#[from] PathError),
    /// The config didn't load, or the profile isn't in it.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A template reads variables that `vars` doesn't set.
    #[error(
        "the config's templates read {names}, which `vars` doesn't set; add \
         a `name=value` line for each"
    )]
    MissingVars {
        /// The variables with no value.
        names: CommaList<TemplateVariable>,
    },
    /// The repository pins another turbo.
    #[error(transparent)]
    Version(#[from] VersionError),
    /// A setup is broken.
    #[error(transparent)]
    Setups(#[from] SetupProblems),
    /// Turbo couldn't build the graph, or the walks disagreed.
    #[error(transparent)]
    Graph(#[from] GraphError),
    /// The planner refused the request.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// A tag names no capability, pool or overlay.
    #[error(transparent)]
    Tagged(#[from] TagProblem),
    /// An output or the summary couldn't be written.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// The async runtime didn't start.
    #[error("couldn't start the async runtime: {0}")]
    Runtime(#[source] io::Error),
    /// A value couldn't be written as JSON.
    #[error("couldn't write JSON: {0}")]
    Json(#[from] serde_json::Error),
}

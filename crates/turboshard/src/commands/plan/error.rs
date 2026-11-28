//! Why `plan` fails, and the exit code each reason takes.

mod tagged;

use std::io;

use turbopath::PathError;
use turboshard_plan::{CommaList, ErrorKind, PlanError, TemplateVariable};

use super::setups::SetupProblems;
use crate::actions::protocol::ProtocolError;
use crate::config::ConfigError;
use crate::exit::{Classified, Exit, Location};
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

impl Classified for PlanError {
    fn exit(&self) -> Exit {
        match self.error_kind() {
            ErrorKind::Config => Exit::Config,
            ErrorKind::Routing => Exit::NoPool,
            ErrorKind::Internal => Exit::Other,
        }
    }
}

impl Classified for PlanFailure {
    fn exit(&self) -> Exit {
        match self {
            Self::NoWorkspace
            | Self::Config(_)
            | Self::MissingVars { .. }
            | Self::Setups(_) => Exit::Config,
            Self::Version(error) => error.exit(),
            Self::Graph(error) => error.exit(),
            Self::Plan(error) => error.exit(),
            Self::Tagged(error) => error.exit(),
            Self::Protocol(error) => error.exit(),
            Self::Workspace(_) | Self::Runtime(_) | Self::Json(_) => {
                Exit::Other
            }
        }
    }

    fn location(&self) -> Option<Location> {
        match self {
            Self::Config(error) => error.location(),
            Self::Setups(problems) => problems.location(),
            Self::Tagged(error) => error.location(),
            _ => None,
        }
    }
}

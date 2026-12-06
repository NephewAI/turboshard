//! Why `plan` fails.

mod refused_tag_error;

use itertools::Itertools;
use turboshard_plan::{PlanError, TemplateVariable};

use super::setups::LocatedCheckErrors;
use crate::commands::{MissingRunVariableError, WorkspaceError};
use turboshard_config::ConfigError;
use turboshard_setups::protocol::ProtocolError;
use turboshard_turbo::graph::GraphError;
use turboshard_turbo::version::VersionError;

pub use self::refused_tag_error::RefusedTagError;

/// Why the plan failed.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum PlanCommandError {
    /// There is no checkout to plan.
    #[error(transparent)]
    PlanWorkspace(#[from] WorkspaceError),
    /// The config didn't load, or the profile isn't in it.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Config(#[from] ConfigError),
    /// A template reads variables that `vars` doesn't set.
    #[error(
        "the config's templates read {}, which `vars` doesn't set; add \
         a `name=value` line for each",
        .names.iter().join(", ")
    )]
    MissingVars {
        /// The variables with no value.
        names: Vec<TemplateVariable>,
    },
    /// The repository pins another turbo.
    #[error(transparent)]
    Version(#[from] VersionError),
    /// A setup is broken.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Setups(#[from] LocatedCheckErrors),
    /// Turbo couldn't build the graph, or the walks disagreed.
    #[error(transparent)]
    Graph(#[from] GraphError),
    /// The planner refused the request.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// A tag names no capability, pool or overlay.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Tagged(#[from] RefusedTagError),
    /// An output or the summary couldn't be written.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// The run's identity isn't set, so plan.json has no key.
    #[error(transparent)]
    RunKey(#[from] MissingRunVariableError),
    /// A value couldn't be written as JSON.
    #[error("couldn't write JSON")]
    Json(#[from] serde_json::Error),
}

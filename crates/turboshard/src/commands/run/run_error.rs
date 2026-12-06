//! Why a shard run or a gate's reading couldn't finish.

use crate::actions::api::GitHubError;
use crate::commands::{
    GitHubUnavailableError, LocatedCheckErrors, MissingRunVariableError,
    WorkspaceError,
};
use turboshard_config::ConfigError;
use turboshard_setups::ContextError;
use turboshard_setups::protocol::ProtocolError;
use turboshard_turbo::cache::CacheError;

/// Why a shard run or a gate's reading couldn't finish.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum RunError {
    /// There is no checkout to run in.
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
    /// The config didn't load.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Config(#[from] ConfigError),
    /// A setup is broken.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Setups(#[from] LocatedCheckErrors),
    /// The setups' contexts couldn't be made.
    #[error(transparent)]
    Contexts(#[from] ContextError),
    /// The runner's files or log couldn't be written.
    #[error(transparent)]
    RunnerProtocol(#[from] ProtocolError),
    /// The remote cache couldn't be set up or read.
    #[error(transparent)]
    Cache(#[from] CacheError),
    /// GitHub can't be asked.
    #[error(transparent)]
    Unavailable(#[from] GitHubUnavailableError),
    /// GitHub didn't answer.
    #[error(transparent)]
    GitHub(#[from] GitHubError),
    /// A record couldn't be written as JSON.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A task or setup of the shard failed.
    #[error("the shard failed")]
    ShardFailed,
    /// The run's key needs a variable the runner didn't set.
    #[error(transparent)]
    RunKey(#[from] MissingRunVariableError),
    /// A value the run needs on GitHub is missing.
    #[error("`{name}` isn't set: this isn't a GitHub Actions step")]
    Missing {
        /// The variable.
        name: String,
    },
}

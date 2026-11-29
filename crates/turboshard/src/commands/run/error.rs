//! Why a shard run or a gate's reading couldn't finish.

use crate::actions::api::{ApiUrlError, GitHubError, SlugError};
use crate::actions::protocol::{Message, ProtocolError};
use crate::actions::setups::{CheckErrors, ContextError};
use crate::config::ConfigError;
use crate::environment::Reason;
use crate::turbo::cache::CacheError;

/// Why a shard run or a gate's reading couldn't finish.
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// Neither `GITHUB_WORKSPACE` nor the working directory is known.
    #[error("there is no checkout to run in: set `GITHUB_WORKSPACE`")]
    NoWorkspace,
    /// The tokio runtime didn't start.
    #[error("couldn't start the async runtime: {0}")]
    Runtime(std::io::Error),
    /// The checkout's path isn't absolute.
    #[error("the checkout isn't an absolute path: {0}")]
    Root(Reason),
    /// The config didn't load.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A setup failed its static checks.
    #[error(transparent)]
    Checks(#[from] CheckErrors),
    /// The setups' contexts couldn't be made.
    #[error(transparent)]
    Contexts(#[from] ContextError),
    /// The runner's files or log couldn't be written.
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    /// The remote cache couldn't be set up or read.
    #[error(transparent)]
    Cache(#[from] CacheError),
    /// GitHub didn't answer.
    #[error(transparent)]
    GitHub(#[from] GitHubError),
    /// `GITHUB_REPOSITORY` isn't `owner/name`.
    #[error(transparent)]
    Repository(#[from] SlugError),
    /// `GITHUB_API_URL` isn't a URL.
    #[error("`GITHUB_API_URL` isn't an https URL: {0}")]
    ApiUrl(ApiUrlError),
    /// A file of the run couldn't be written.
    #[error("couldn't write {what}: {source}")]
    Write {
        /// The file.
        what: Message,
        /// What the disk said.
        source: std::io::Error,
    },
    /// A record couldn't be written as JSON.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A task or setup of the shard failed.
    #[error("the shard failed")]
    ShardFailed,
    /// A value the run needs on GitHub is missing.
    #[error("`{name}` isn't set: this isn't a GitHub Actions step")]
    Missing {
        /// The variable.
        name: Message,
    },
}

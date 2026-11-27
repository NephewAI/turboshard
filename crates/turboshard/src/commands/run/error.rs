//! Why a shard run or a gate's reading couldn't finish.

use crate::actions::api::{GitHubError, SlugError};
use crate::actions::protocol::{Message, ProtocolError};
use crate::actions::setups::{CheckErrors, ContextError};
use crate::config::ConfigError;
use crate::environment::Reason;
use crate::exit::{Classified, Exit};
use crate::turbo::cache::CacheError;
use crate::turbo::shard::ShardError;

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
    /// A capability's setup can't be read as the runner reads it.
    #[error("capability `{capability}`: {reason}")]
    Recipe {
        /// The capability.
        capability: Message,
        /// What is wrong.
        reason: Reason,
    },
    /// A setup failed its static checks.
    #[error(transparent)]
    Checks(#[from] CheckErrors),
    /// The setups' contexts couldn't be made.
    #[error(transparent)]
    Contexts(#[from] ContextError),
    /// The shard couldn't run.
    #[error(transparent)]
    Shard(#[from] ShardError),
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
    #[error("`GITHUB_API_URL` isn't a URL: {0}")]
    ApiUrl(url::ParseError),
    /// A file of the run couldn't be written.
    #[error("couldn't write {what}: {source}")]
    Write {
        /// The file.
        what: Message,
        /// What the disk said.
        source: std::io::Error,
    },
    /// A value the run needs on GitHub is missing.
    #[error("`{name}` isn't set: this isn't a GitHub Actions step")]
    Missing {
        /// The variable.
        name: Message,
    },
}

impl Classified for RunError {
    fn exit(&self) -> Exit {
        match self {
            Self::Config(error) => error.exit(),
            Self::Shard(error) => error.exit(),
            Self::Protocol(error) => error.exit(),
            Self::Recipe { .. }
            | Self::Checks(_)
            | Self::Contexts(_)
            | Self::Repository(_)
            | Self::ApiUrl(_)
            | Self::Missing { .. }
            | Self::Root(_)
            | Self::NoWorkspace => Exit::Config,
            Self::Runtime(_)
            | Self::Cache(_)
            | Self::GitHub(_)
            | Self::Write { .. } => Exit::Other,
        }
    }
}

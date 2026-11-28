//! What fails a case before its assertions run.

use crate::environment::EnvironmentError;

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CaseError {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// Turbo's graph failed.
    #[error(transparent)]
    Graph(#[from] crate::turbo::graph::GraphError),
    /// The environment didn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// A record didn't read.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] crate::turbo::cache::CacheError),
    /// The command under test failed.
    #[error("the command failed: {0}")]
    Run(String),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
}

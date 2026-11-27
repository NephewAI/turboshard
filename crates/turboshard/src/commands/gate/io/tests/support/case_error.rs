//! What fails a case before its assertions run.

use crate::environment::EnvironmentError;
use crate::turbo::cache::CacheError;

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CaseError {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The environment didn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] CacheError),
    /// The runner's files didn't read.
    #[error(transparent)]
    Protocol(#[from] crate::actions::protocol::ProtocolError),
    /// The gate's I/O failed.
    #[error(transparent)]
    Gate(#[from] crate::commands::RunError),
}

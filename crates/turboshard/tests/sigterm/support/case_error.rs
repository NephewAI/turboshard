//! What fails a case before its assertions run.

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// The disk or a process refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The entry didn't serialize.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A signal couldn't be sent.
    #[error(transparent)]
    Signal(#[from] nix::Error),
    /// Something the case waited for didn't happen.
    #[error("{0}")]
    Wrong(String),
}

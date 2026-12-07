//! The error type for test setup that fails before a case's assertions run.

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TestFailure {
    /// The disk refused a read or a write.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// Turbo failed.
    #[error(transparent)]
    Turbo(#[from] crate::TurboError),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
}

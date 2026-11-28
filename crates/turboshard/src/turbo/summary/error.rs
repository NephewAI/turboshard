//! Why the summary could not be read.

use crate::turbo::cache::Cause;

/// Why the summary could not be read.
#[derive(Debug, thiserror::Error)]
pub enum SummaryError {
    /// Turbo wrote no summary.
    #[error("turbo wrote no run summary under .turbo/runs")]
    Missing,
    /// The directory or file could not be read.
    #[error("couldn't read the run summary: {0}")]
    Io(Cause),
    /// The file is not a summary.
    #[error("the run summary doesn't parse: {0}")]
    Parse(Cause),
}

impl SummaryError {
    /// A read failure from `error`.
    pub(super) fn io(error: impl std::fmt::Display) -> Self {
        Self::Io(Cause::from(error.to_string()))
    }

    /// A parse failure from `error`.
    pub(super) fn parse(error: impl std::fmt::Display) -> Self {
        Self::Parse(Cause::from(error.to_string()))
    }
}

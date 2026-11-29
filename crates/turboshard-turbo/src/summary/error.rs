//! Why the summary could not be read.

/// Why the summary could not be read.
#[derive(Debug, thiserror::Error)]
pub enum SummaryError {
    /// Turbo wrote no summary.
    #[error("turbo wrote no run summary under .turbo/runs")]
    Missing,
    /// The directory or file could not be read.
    #[error("couldn't read the run summary: {0}")]
    Io(String),
    /// The file is not a summary.
    #[error("the run summary doesn't parse: {0}")]
    Parse(String),
}

impl SummaryError {
    /// A read failure from `error`.
    pub(super) fn from_io(error: impl std::fmt::Display) -> Self {
        Self::Io(error.to_string())
    }

    /// A parse failure from `error`.
    pub(super) fn from_parse(error: impl std::fmt::Display) -> Self {
        Self::Parse(error.to_string())
    }
}

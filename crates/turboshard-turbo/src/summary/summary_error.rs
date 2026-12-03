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

impl From<std::io::Error> for SummaryError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

impl From<serde_json::Error> for SummaryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Parse(error.to_string())
    }
}

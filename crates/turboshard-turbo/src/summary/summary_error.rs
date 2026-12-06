//! Why the summary could not be read.

/// Why the summary could not be read.
#[derive(Debug, thiserror::Error)]
pub enum SummaryError {
    /// Turbo wrote no summary.
    #[error("turbo wrote no run summary under .turbo/runs")]
    Missing,
    /// The directory or file could not be read.
    #[error("couldn't read the run summary: {0}")]
    Io(#[from] std::io::Error),
    /// The file is not a summary.
    #[error("the run summary doesn't parse: {0}")]
    Parse(#[from] serde_json::Error),
}

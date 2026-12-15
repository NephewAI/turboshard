//! The error for plan job outputs that cannot be written.

use super::OutputBytes;

/// # Outputs Error
///
/// The reason the plan job's outputs cannot be written: they cannot be
/// rendered as JSON, or together they are over the budget that keeps them
/// under GitHub's 1 MiB limit for all of a job's outputs. A matrix holds no
/// tasks, so the second happens only when the shards far outnumber the limit
/// of 256 per group.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutputsError {
    /// An output could not be rendered as JSON.
    #[error("couldn't write an output of the plan job as JSON: {0}")]
    Json(String),
    /// The outputs together are over the budget.
    #[error(
        "the plan job's outputs take {} bytes, over the {} bytes that fit \
         GitHub's 1 MiB limit for all of a job's outputs",
        .size.0, .limit.0
    )]
    TooLarge {
        /// The size of all of the outputs.
        size: OutputBytes,
        /// The size that the outputs must stay under.
        limit: OutputBytes,
    },
}

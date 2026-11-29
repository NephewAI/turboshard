//! Why the contexts couldn't be made.

/// Why the contexts couldn't be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContextError {
    /// The event file isn't JSON.
    #[error("couldn't read the event file: {reason}")]
    Event {
        /// What went wrong.
        reason: String,
    },
    /// The matrix entry didn't serialize.
    #[error("the shard entry isn't JSON: {reason}")]
    MatrixContext {
        /// What went wrong.
        reason: String,
    },
}

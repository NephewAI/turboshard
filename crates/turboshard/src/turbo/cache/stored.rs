//! Whether a value reached the cache.

/// Whether a value reached the cache; a failed store only warns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    /// Handed to turbo's cache.
    Queued,
    /// Not stored; a warning says why.
    Warned,
}

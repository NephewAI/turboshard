//! How the shard ended.

/// How the shard ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShardExit {
    /// Every task passed, or was a cache hit.
    Passed,
    /// A task or a setup failed.
    TaskFailed,
    /// A signal stopped the run.
    Interrupted,
    /// The plan's hashes are not turbo's; the shard fails with exit 4.
    HashMismatch,
}

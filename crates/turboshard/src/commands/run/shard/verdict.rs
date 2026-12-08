//! The verdict of a shard that ran to the end, and the exit it asks for.

use bolero_generator::TypeGenerator;

/// # Shard Verdict
///
/// How a shard that ran to the end came out: every task and setup passed, or at
/// least one failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum ShardVerdict {
    /// Every task and setup of the shard passed.
    Passed,
    /// A task or a setup of the shard failed.
    Failed,
}

impl ShardVerdict {
    /// # Conclude Shard
    ///
    /// Turns a failed shard into an error, which makes the action exit with 1,
    /// and a passed shard into success.
    pub(crate) fn conclude_shard(self) -> eyre::Result<()> {
        match self {
            Self::Passed => Ok(()),
            Self::Failed => Err(eyre::Report::msg("the shard failed")),
        }
    }
}

#[cfg(test)]
mod verdict_tests;

//! The `run` command, which runs one shard's setups and tasks and then reports
//! to the runner and GitHub.

mod cancellation;
mod failed;
mod log;
mod markdown_table;
mod setup_gate;
mod shard;

/// The message that a failed shard reports as its error.
pub(crate) const SHARD_FAILED: &str = "the shard failed";

pub use self::failed::FailedTasks;
pub use self::log::RunLog;
pub use self::markdown_table::{MarkdownTable, TableCell};
pub(super) use self::shard::ShardRun;

#[cfg(test)]
mod tests;

//! `command: run`: one shard's setups and tasks, then the GitHub side.

mod cancellation;
mod failed;
mod log;
mod markdown_table;
mod setup_gate;
mod shard;

/// What a failed shard says.
pub(crate) const SHARD_FAILED: &str = "the shard failed";

pub use self::failed::FailedTasks;
pub use self::log::RunLog;
pub use self::markdown_table::{MarkdownTable, TableCell};
pub(super) use self::shard::ShardRun;

#[cfg(test)]
mod tests;

//! The `run` command, which runs one shard's setups and tasks and then reports
//! to the runner and GitHub.

mod cancellation;
mod failed;
mod log;
mod markdown_table;
mod setup_gate;
pub(crate) mod shard;

pub use self::failed::FailedTasks;
pub use self::log::RunLog;
pub use self::markdown_table::{MarkdownTable, TableCell};
pub(super) use self::shard::ShardRun;

#[cfg(test)]
mod run_tests;

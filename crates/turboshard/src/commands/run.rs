//! `command: run`: one shard's setups and tasks, then the GitHub side.

mod failed_store;
mod failed_tasks;
mod markdown_table;
mod run_cancellation;
mod run_log;
mod setup_gate;
mod shard_execution;
mod shard_finish;
mod shard_report;
mod shard_run;
mod shard_settlement;

/// What a failed shard says.
pub(crate) const SHARD_FAILED: &str = "the shard failed";

pub use self::failed_tasks::FailedTasks;
pub use self::markdown_table::{MarkdownTable, TableCell};
pub use self::run_log::RunLog;
pub use self::shard_report::ShardReport;
pub(super) use self::shard_run::ShardRun;

#[cfg(test)]
mod tests;

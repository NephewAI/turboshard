//! `command: run`: one shard's setups and tasks, then the GitHub side.

mod run_cancellation;
mod run_error;
mod shard_execution;
mod failed_tasks;
mod shard_finish;
mod run_log;
mod shard_report;
mod shard_settlement;
mod setup_gate;
mod shard_run;
mod failed_store;
mod markdown_table;

pub use self::run_error::RunError;
pub use self::failed_tasks::FailedTasks;
pub use self::run_log::{RunLog, SetupLines};
pub use self::shard_report::ShardReport;
pub(super) use self::shard_run::ShardRun;
pub use self::failed_store::FailedStore;
pub use self::markdown_table::{MarkdownTable, TableCell};

#[cfg(test)]
mod tests;

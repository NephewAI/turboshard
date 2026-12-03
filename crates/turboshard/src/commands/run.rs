//! `command: run`: one shard's setups and tasks, then the GitHub side.

mod cancel;
mod error;
mod execution;
mod failed_tasks;
mod finish;
mod log;
mod report;
mod settled;
mod setup_gate;
mod shard_run;
mod store;
mod table;

pub use self::error::RunError;
pub use self::failed_tasks::FailedTasks;
pub use self::log::{RunLog, SetupLines};
pub use self::report::ShardReport;
pub(super) use self::shard_run::ShardRun;
pub use self::store::FailedStore;
pub use self::table::{MarkdownTable, TableCell};

#[cfg(test)]
mod tests;

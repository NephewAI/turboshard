//! The run of one shard: its tasks, their settlement, the report and the files
//! the shard stores.

mod execution;
mod finish;
mod report;
mod run;
mod settlement;
mod store;

pub use self::report::ShardReport;
pub(in crate::commands) use self::run::ShardRun;

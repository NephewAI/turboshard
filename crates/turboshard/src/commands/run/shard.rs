//! The run of one shard: its tasks, their settlement, and the report.

mod execution;
mod finish;
mod report;
mod run;
mod settlement;

pub use self::report::ShardReport;
pub(in crate::commands) use self::run::ShardRun;

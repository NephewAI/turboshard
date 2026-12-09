//! The run of one shard: its tasks, their settlement, the report and its
//! verdict.

mod execution;
mod finish;
mod report;
mod run;
mod settlement;
mod verdict;

pub use self::report::ShardReport;
pub(in crate::commands) use self::run::ShardRun;
pub(crate) use self::verdict::ShardVerdict;

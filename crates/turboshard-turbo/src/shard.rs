//! Runs one matrix entry in process as a turbo run of exactly its tasks, and
//! reads back its summary.

mod hash_mismatch;
mod logger;
mod options;
mod outcome;
mod run;
mod shared_walk;
mod signals;
mod summary;

pub use hash_mismatch::{
    CauseReport, DependencyChange, EnvChange, HashCause, HashMismatch,
    HashPart, InputChange, PartChange,
};
pub use logger::TerminalLogger;
pub use options::ShardOptions;
pub use outcome::{ShardExit, ShardOutcome};
pub use run::ShardTurboRun;
pub use signals::ShardSignals;
pub use summary::{
    InputPath, RunSummary, SummaryHashParts, SummaryPaths, SummaryTask,
    TaskExecution, TaskExitCode, TaskHashing,
};

#[cfg(test)]
mod shard_tests;

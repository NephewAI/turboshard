//! Runs one matrix entry in process: turbo's run for exactly its tasks.

mod hash_mismatch;
mod logger;
mod options;
mod outcome;
mod run;
mod signals;
mod summary;

pub use logger::TerminalLogger;
pub use options::ShardOptions;
pub use outcome::{ShardExit, ShardOutcome};
pub use run::ShardTurboRun;
pub use signals::ShardSignals;
pub use summary::{
    RunSummary, SummaryPaths, SummaryTask, TaskExecution, TaskExitCode,
};

#[cfg(test)]
mod tests;

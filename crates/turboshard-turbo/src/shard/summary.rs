//! Reads turbo's run summary file from `.turbo/runs` back into tasks and their
//! failures.

mod exit_code;
mod hashing;
mod input_path;
mod paths;
mod raw;
mod run;

pub use exit_code::TaskExitCode;
pub use hashing::{SummaryHashParts, TaskHashing};
pub use input_path::InputPath;
pub use paths::SummaryPaths;
pub use run::{RunSummary, SummaryTask, TaskExecution};

#[cfg(test)]
mod summary_tests;

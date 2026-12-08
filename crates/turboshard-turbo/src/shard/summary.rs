//! Reads turbo's run summary file from `.turbo/runs` back into tasks and their
//! failures.

mod exit_code;
mod paths;
mod run;

pub use exit_code::TaskExitCode;
pub use paths::SummaryPaths;
pub use run::{RunSummary, SummaryTask, TaskExecution};

#[cfg(test)]
mod summary_tests;

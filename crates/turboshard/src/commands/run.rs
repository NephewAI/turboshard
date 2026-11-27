//! `command: run`: one shard's setups and tasks, then the GitHub side.

mod cancel;
mod error;
mod execution;
mod finish;
mod github;
mod log;
mod prepared;
mod recipes;
mod report;
mod settled;
mod store;
mod table;
mod workspace;

use std::process::ExitCode;

pub use self::error::RunError;
pub use self::github::Connection;
pub use self::log::{Cancelling, Elapsed, Failures, RunLog, SetupLines};
pub use self::recipes::Recipes;
pub use self::report::ShardReport;
pub use self::store::FailedStore;
pub use self::table::{Cell, Table};
pub use self::workspace::Workspace;
use super::RunInputs;
use crate::environment::Environment;
use crate::exit::{Context, Failure};

/// The run command.
#[derive(Debug, Clone, Copy)]
pub struct Run;

impl Run {
    /// Runs the shard under its own multi-thread runtime and exits by it.
    pub fn run(
        inputs: &RunInputs,
        environment: &Environment,
    ) -> Result<ExitCode, Failure> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(RunError::Runtime)?;
        runtime.block_on(Self::execute(inputs, environment))
    }

    /// Prepares the shard and runs it.
    async fn execute(
        inputs: &RunInputs,
        environment: &Environment,
    ) -> Result<ExitCode, Failure> {
        let prepared = prepared::Prepared::new(inputs, environment)
            .context("couldn't prepare the shard")?;
        execution::Execution(&prepared).go().await
    }
}

#[cfg(test)]
mod tests;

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

use eyre::WrapErr as _;

pub use self::error::RunError;
pub use self::failed_tasks::FailedTasks;
pub use self::log::{RunLog, SetupLines};
pub use self::report::ShardReport;
use self::shard_run::ShardRun;
pub use self::store::FailedStore;
pub use self::table::{MarkdownTable, TableCell};
use super::RunInputs;
use crate::environment::ProcessEnvironment;

/// The run command.
#[derive(Debug, Clone, Copy)]
pub struct RunCommand;

impl RunCommand {
    /// Prepares the shard and runs it.
    pub async fn run_shard(
        inputs: &RunInputs,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<()> {
        let shard = ShardRun::new(inputs, environment)
            .wrap_err("couldn't prepare the shard")?;
        shard.execute_shard().await
    }
}

#[cfg(test)]
mod tests;

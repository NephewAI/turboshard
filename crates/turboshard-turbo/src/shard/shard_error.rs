//! Why a shard could not run.

use turboshard_plan::TaskKey;

use crate::graph::GraphError;
use crate::summary::SummaryError;

/// Why a shard could not run.
#[derive(Debug, thiserror::Error)]
pub enum ShardError {
    /// Turbo's run could not be built.
    #[error(transparent)]
    TaskGraph(#[from] GraphError),
    /// Turbo's run failed outright.
    #[error("turbo run: {0}")]
    Run(Box<turborepo_run::Error>),
    /// Turbo's summary could not be read.
    #[error(transparent)]
    Summary(#[from] SummaryError),
    /// The plan's hash is not turbo's.
    #[error(
        "hash mismatch for {task}\n   plan (shared walk): {plan}   \
         turbo in this shard: {turbo}"
    )]
    HashMismatch {
        /// The task.
        task: TaskKey,
        /// The plan's hash, shortened.
        plan: String,
        /// Turbo's hash, shortened.
        turbo: String,
    },
}

impl From<turborepo_run::Error> for ShardError {
    fn from(error: turborepo_run::Error) -> Self {
        Self::Run(Box::new(error))
    }
}

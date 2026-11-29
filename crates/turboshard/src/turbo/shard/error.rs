//! Why a shard could not run.

use turboshard_plan::TaskKey;

use crate::turbo::cache::Cause;
use crate::turbo::graph::GraphError;
use crate::turbo::summary::SummaryError;

/// Why a shard could not run.
#[derive(Debug, thiserror::Error)]
pub enum ShardError {
    /// Turbo's run could not be built.
    #[error(transparent)]
    Graph(#[from] GraphError),
    /// The signal handlers could not be registered.
    #[error("couldn't listen for signals: {0}")]
    Signals(Cause),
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
        plan: Abbreviated,
        /// Turbo's hash, shortened.
        turbo: Abbreviated,
    },
}

text_type!(
    /// A hash cut to its first characters, for messages.
    Abbreviated
);

impl From<turborepo_run::Error> for ShardError {
    fn from(error: turborepo_run::Error) -> Self {
        Self::Run(Box::new(error))
    }
}

impl ShardError {
    /// A signal registration failure from `error`.
    pub(super) fn signals(error: impl std::fmt::Display) -> Self {
        Self::Signals(Cause::from(error.to_string()))
    }
}

//! The error type for everything in this crate that can fail: graph loading,
//! cache access, shard runs and summaries.

use turboshard_plan::{PlanError, TaskKey};

/// # Turbo Integration Error
///
/// The reason that turbo's graph, run, summary or remote cache could
/// not be used.
#[derive(Debug, thiserror::Error)]
pub enum TurboError {
    /// Setting up the remote cache failed, usually because of a bad token or
    /// API URL.
    #[error(
        "couldn't set up the remote cache: {0}; \
         check the cache token and API URL"
    )]
    CacheSetup(String),
    /// The remote cache refused a request or lost a stored value.
    #[error("the remote cache failed: {0}")]
    Cache(String),
    /// A file that the run stages could not be read or written.
    #[error("couldn't read or write a file the run stages")]
    Io(#[from] std::io::Error),
    /// The pnpm lockfile could not be parsed.
    #[error("couldn't parse pnpm-lock.yaml: {0}")]
    Lockfile(String),
    /// A stored value or run summary is not the JSON that turboshard writes.
    #[error("a stored value or run summary isn't the JSON turboshard writes")]
    Json(#[from] serde_json::Error),
    /// Turbo finished without writing a run summary under `.turbo/runs`.
    #[error(
        "turbo wrote no run summary under .turbo/runs; \
         check that turbo ran the shard's tasks"
    )]
    SummaryMissing,
    /// Turbo's configuration could not be resolved.
    #[error("turbo config: {0}")]
    TurboConfig(Box<turborepo_config::Error>),
    /// Turbo's run options could not be resolved.
    #[error("turbo options: {0}")]
    TurboOptions(Box<turborepo_run_opts::Error>),
    /// Turbo's run builder or the run itself failed.
    #[error("turbo run: {0}")]
    TurboRun(Box<turborepo_run::Error>),
    /// Turbo's query layer failed while answering a question about the run.
    #[error("turbo query: {0}")]
    TurboQuery(Box<turborepo_query_api::Error>),
    /// A task in the run has no definition in `turbo.json`.
    #[error(
        "turbo has no definition for {0}; \
         define the task in turbo.json"
    )]
    MissingDefinition(TaskKey),
    /// The planner rejected the tasks, so they do not form a list that
    /// dependency positions can index.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// The blocking thread that builds turbo's run panicked or was cancelled;
    /// the text is the join error.
    #[error("the graph thread failed: {0}")]
    GraphThread(String),
    /// The commit could not be checked out into a temporary directory to redo
    /// the plan's walk of a task's input files; the text is the reason.
    #[error("couldn't check out the commit to redo the plan's walk: {0}")]
    CleanCheckout(String),
    /// A task's planned hash differs from the hash that turbo computed inside
    /// the shard.
    #[error(
        "hash mismatch for {task}\n   plan (shared walk): {plan}   \
         turbo in this shard: {turbo}{causes}"
    )]
    HashMismatch {
        /// The task whose hashes differ.
        task: TaskKey,
        /// The hash from the plan's shared walk, shortened for display.
        plan: String,
        /// The hash that turbo computed in this shard, shortened for display.
        turbo: String,
        /// The components of the hash that differ, one block of lines for each,
        /// each line starting with a line break.
        causes: String,
    },
}

impl TurboError {
    /// Wraps a remote cache setup failure from `error`, which has no `From`
    /// conversion of its own.
    pub(crate) fn from_setup(error: &impl std::fmt::Display) -> Self {
        Self::CacheSetup(error.to_string())
    }
}

impl From<turbopath::PathError> for TurboError {
    fn from(error: turbopath::PathError) -> Self {
        Self::Io(std::io::Error::other(error))
    }
}

impl From<turborepo_cache::CacheError> for TurboError {
    fn from(error: turborepo_cache::CacheError) -> Self {
        Self::Cache(error.to_string())
    }
}

/// Implements `From` for each of turbo's error types by boxing it into the
/// matching `TurboError` variant.
macro_rules! from_turbo {
    ($($error:ty => $variant:ident),*) => {$(
        impl From<$error> for TurboError {
            fn from(error: $error) -> Self {
                Self::$variant(Box::new(error))
            }
        }
    )*};
}

from_turbo!(
    turborepo_config::Error => TurboConfig,
    turborepo_run_opts::Error => TurboOptions,
    turborepo_run::Error => TurboRun,
    turborepo_query_api::Error => TurboQuery
);

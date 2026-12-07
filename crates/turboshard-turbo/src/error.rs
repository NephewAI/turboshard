//! The error type for everything in this crate that can fail: graph loading,
//! cache access, shard runs, summaries and version checks.

use itertools::Itertools;
use turboshard_plan::{PlanError, ReportCount, TaskKey};

use crate::version::PinSource;

/// # Turbo Integration Error
///
/// The reason that turbo's graph, run, summary, remote cache or version could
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
    /// Turbo's stock walk and the shared walk computed different task hashes.
    #[error(
        "the stock and shared walks disagree on {total} task(s), first {}",
        .first.iter().join(", ")
    )]
    WalksDisagree {
        /// The first few tasks whose hashes differ between the two walks.
        first: Vec<TaskKey>,
        /// The total number of tasks whose hashes differ between the two walks.
        total: ReportCount,
    },
    /// A task's planned hash differs from the hash that turbo computed inside
    /// the shard.
    #[error(
        "hash mismatch for {task}\n   plan (shared walk): {plan}   \
         turbo in this shard: {turbo}"
    )]
    HashMismatch {
        /// The task whose hashes differ.
        task: TaskKey,
        /// The hash from the plan's shared walk, shortened for display.
        plan: String,
        /// The hash that turbo computed in this shard, shortened for display.
        turbo: String,
    },
    /// The root `package.json` could not be parsed.
    #[error("couldn't read the root package.json: {0}")]
    PackageJson(String),
    /// The root `package.json` lists no turbo dependency.
    #[error(
        "the repository has no turbo dependency: package.json lists none in \
         devDependencies or dependencies; add turbo to devDependencies"
    )]
    NoTurbo,
    /// Turbo's version could not be resolved from the package manager's
    /// lockfile.
    #[error(
        "couldn't resolve turbo from the lockfile: {0}; \
         run your package manager's install to refresh it"
    )]
    Lockfile(String),
    /// The lockfile has no resolution for the turbo range that `package.json`
    /// asks for.
    #[error(
        "the lockfile has no resolution for turbo {range}; \
         run your package manager's install to refresh it"
    )]
    UnresolvedTurbo {
        /// The semver range that `package.json` asks for.
        range: String,
    },
    /// The turbo version the repository pins differs from the one this build
    /// links.
    #[error(
        "turbo version mismatch: the repository pins turbo {repo} ({pin}), \
         and this build links turbo {linked}: pin turbo {linked}, or use a \
         turboshard release built for {repo}"
    )]
    VersionMismatch {
        /// The turbo version the repository pins.
        repo: semver::Version,
        /// The place the repository's turbo version was read from.
        pin: PinSource,
        /// The turbo version this build links.
        linked: semver::Version,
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

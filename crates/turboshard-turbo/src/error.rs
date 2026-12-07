//! The one error turbo's side of turboshard fails with.

use itertools::Itertools;
use turboshard_plan::{PlanError, ReportCount, TaskKey};

use crate::version::PinSource;

/// Why turbo's graph, run, summary, cache or version couldn't be used.
#[derive(Debug, thiserror::Error)]
pub enum TurboError {
    /// The remote cache could not be set up.
    #[error(
        "couldn't set up the remote cache: {0}; \
         check the cache token and API URL"
    )]
    CacheSetup(String),
    /// The cache refused or lost the value.
    #[error("the remote cache failed: {0}")]
    Cache(String),
    /// A file couldn't be read or written.
    #[error("couldn't read or write a file the run stages")]
    Io(#[from] std::io::Error),
    /// A value is not the JSON this build writes.
    #[error("a stored value or run summary isn't the JSON turboshard writes")]
    Json(#[from] serde_json::Error),
    /// Turbo wrote no summary.
    #[error(
        "turbo wrote no run summary under .turbo/runs; \
         check that turbo ran the shard's tasks"
    )]
    SummaryMissing,
    /// Turbo's configuration did not resolve.
    #[error("turbo config: {0}")]
    TurboConfig(Box<turborepo_config::Error>),
    /// The run options did not resolve.
    #[error("turbo options: {0}")]
    TurboOptions(Box<turborepo_run_opts::Error>),
    /// The run builder or the run itself failed.
    #[error("turbo run: {0}")]
    TurboRun(Box<turborepo_run::Error>),
    /// Turbo's query layer failed.
    #[error("turbo query: {0}")]
    TurboQuery(Box<turborepo_query_api::Error>),
    /// A task of the run has no definition.
    #[error(
        "turbo has no definition for {0}; \
         define the task in turbo.json"
    )]
    MissingDefinition(TaskKey),
    /// The tasks do not form a list of positions.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// The blocking thread died.
    #[error("the graph thread failed: {0}")]
    GraphThread(String),
    /// The stock and shared walks hash differently.
    #[error(
        "the stock and shared walks disagree on {total} task(s), first {}",
        .first.iter().join(", ")
    )]
    WalksDisagree {
        /// The first tasks that differ.
        first: Vec<TaskKey>,
        /// How many differ.
        total: ReportCount,
    },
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
    /// The root package.json does not parse.
    #[error("couldn't read the root package.json: {0}")]
    PackageJson(String),
    /// The repository has no turbo dependency.
    #[error(
        "the repository has no turbo dependency: package.json lists none in \
         devDependencies or dependencies; add turbo to devDependencies"
    )]
    NoTurbo,
    /// The package manager or its lockfile couldn't be read.
    #[error(
        "couldn't resolve turbo from the lockfile: {0}; \
         run your package manager's install to refresh it"
    )]
    Lockfile(String),
    /// The lockfile has no entry for the range.
    #[error(
        "the lockfile has no resolution for turbo {range}; \
         run your package manager's install to refresh it"
    )]
    UnresolvedTurbo {
        /// The range package.json asks for.
        range: String,
    },
    /// The repository's turbo is not the linked one.
    #[error(
        "turbo version mismatch: the repository pins turbo {repo} ({pin}), \
         and this build links turbo {linked}: pin turbo {linked}, or use a \
         turboshard release built for {repo}"
    )]
    VersionMismatch {
        /// The repository's version.
        repo: semver::Version,
        /// Where it came from.
        pin: PinSource,
        /// The linked version.
        linked: semver::Version,
    },
}

impl TurboError {
    /// A setup failure from `error`, which has no `From` of its own.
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

/// Wraps turbo's error types in boxes.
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

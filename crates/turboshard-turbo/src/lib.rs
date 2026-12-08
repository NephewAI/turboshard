//! Turbo's task graph, remote cache and shard run behind turboshard's own
//! types. This is the only crate that names turborepo's crates.

mod cache;
mod error;
mod graph;
mod scheduler;
mod settings;
mod shard;

#[cfg(test)]
mod lib_tests;

#[cfg(feature = "mock")]
pub use cache::CacheMock;
pub use cache::{CacheLookup, FailedRecord, RemoteCache, RunKey};
pub use error::TurboError;
pub use graph::{
    GraphWalk, LoadOptions, LoadedGraph, PackageManagerCheck, TaskGraph,
};
pub use scheduler::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, SetupExports,
};
pub use settings::TurboSettings;
pub use shard::{
    ShardExit, ShardOptions, ShardOutcome, ShardSignals, ShardTurboRun,
    SummaryTask, TaskExecution, TaskExitCode, TerminalLogger,
};
pub use turbopath::{AbsoluteSystemPathBuf, PathError};

/// # Linked Turbo Version
///
/// The turbo version this build links, read from the patched turborepo's
/// `version.txt` by `build.rs`.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

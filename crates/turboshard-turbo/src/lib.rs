//! Turbo's task graph, remote cache and shard run behind turboshard's own
//! types. This is the only crate that names turborepo's crates.

mod batch;
mod cache;
mod error;
mod graph;
mod scheduler;
mod settings;
mod shard;
mod tag_literal;
mod trace;

#[cfg(test)]
mod lib_tests;

#[cfg(feature = "mock")]
pub use cache::CacheMock;
pub use cache::{CacheConnections, CacheLookup, RemoteCache, RunKey};
pub use error::TurboError;
pub use graph::{GraphWalk, LoadOptions, LoadedGraph, TaskGraph};
pub use scheduler::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, FailureFuture,
    SetupExports, TaskFailureListener,
};
pub use settings::TurboSettings;
pub use shard::{
    CauseReport, DependencyChange, EnvChange, HashCause, HashMismatch,
    HashPart, InputChange, InputPath, PartChange, ShardExit, ShardOptions,
    ShardOutcome, ShardSignals, ShardTurboRun, SummaryHashParts, SummaryTask,
    TaskExecution, TaskExitCode, TaskHashing, TerminalLogger,
};
pub use tag_literal::{TaskTagLiteral, TurboJsonScope};
#[cfg(feature = "mock")]
pub use trace::TestShim;
pub use trace::{
    BlobId, BundleKey, BundlePart, DirectoryListing, FileRead, GitHead, Hazard,
    HeadView, InstalledSets, LockClosures, ManifestFingerprint, ManifestRead,
    MatchContext, MemoryHead, MissKind, MissPath, PackageResolution,
    PackageVersion, PathIndex, RecordedTrace, ShardTracing, StoredBundle,
    StoredTrace, TaskBasis, Trace, TraceBundle, TraceBytes, TraceFinder,
    TraceFindings, TraceIdentity, TraceJson, TraceJudging, TraceMatcher,
    TraceMiss, TraceRecorder, TraceSettings, TraceUnavailable, TraceVersion,
    WeakKey,
};
pub use turbopath::{AbsoluteSystemPathBuf, PathError};

/// # Linked Turbo Version
///
/// The turbo version this build links, read from the patched turborepo's
/// `version.txt` by `build.rs`.
pub const LINKED_VERSION: &str = env!("TURBOSHARD_TURBO_VERSION");

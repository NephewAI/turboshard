//! The stored form of one task run's trace: interned paths and the lists that
//! index into them.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskHash, TaskKey};

use super::blob::BlobId;
use super::key::WeakKey;
use super::manifest::ManifestFingerprint;
use super::resolution::PackageResolution;

/// # Trace Format Version
///
/// The version of the stored trace format, so that a reader can refuse a trace
/// it does not understand.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub enum TraceVersion {
    /// The first format.
    #[serde(rename = "1")]
    One,
}

/// # Interned Path Index
///
/// The position of a path in a trace's path table.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct PathIndex(u32);

impl PathIndex {
    /// Gives the index of the entry at `position` of a path table.
    pub(super) fn at_position(position: usize) -> Self {
        Self(u32::try_from(position).unwrap_or(u32::MAX))
    }

    /// Gives the position in the table, or `None` when it does not fit.
    pub(super) fn to_position(self) -> Option<usize> {
        usize::try_from(self.0).ok()
    }
}

/// # Read File Entry
///
/// A file the task read, with the blob id its content had when the task
/// started to read it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct FileRead(pub PathIndex, pub BlobId);

/// # Read Manifest Entry
///
/// A `package.json` the task read, with the fingerprint of its content.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct ManifestRead(pub PathIndex, pub ManifestFingerprint);

/// # Listed Directory Entry
///
/// A directory the task listed, with the names it held.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct DirectoryListing(
    pub PathIndex,
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<PathIndex>,
);

/// # Trace Identity
///
/// Which run of which task a trace records.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct TraceIdentity {
    /// The task, as `package#task`.
    pub task: TaskKey,
    /// The hash turbo computed for the task; `None` when it computed none.
    pub task_hash: Option<TaskHash>,
    /// The key that groups the traces of the same command; `None` until the
    /// run summary supplies the command and the task definition.
    pub weak_key: Option<WeakKey>,
    /// The workflow run that recorded the trace.
    pub run: RunId,
    /// The attempt of that run.
    pub attempt: RunAttempt,
    /// The shard that ran the task.
    pub shard: ShardName,
}

/// # Task Trace
///
/// Everything one task run's process tree read, as repository-relative paths
/// that index into one shared table. Reads inside `node_modules` are collapsed
/// into package resolutions, and everything outside the repository is kept
/// apart in `outside`, which no key depends on.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::TraceJson;
///
/// let text = r#"{"version":"1","identity":{"task":"app#test",
///     "task_hash":null,"weak_key":null,"run":7,"attempt":1,
///     "shard":"linux-1"},"paths":["src/a.ts"],
///     "reads":[[0,"e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"]],
///     "listings":[],"absent":[],"executables":[],"resolutions":[],
///     "outside":[]}"#;
/// let trace = TraceJson::from(text.to_owned()).decode_trace().unwrap();
/// assert_eq!(trace.read_files().count(), 1);
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct Trace {
    /// The format version.
    pub version: TraceVersion,
    /// Which task run this is.
    pub identity: TraceIdentity,
    /// The interned paths that the lists below index into.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub paths: Vec<String>,
    /// The repository files the task read, each with its blob id.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub reads: Vec<FileRead>,
    /// The repository directories the task listed, with their name sets.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub listings: Vec<DirectoryListing>,
    /// The repository paths the task probed and found missing.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub absent: Vec<PathIndex>,
    /// The programs the task ran, inside the repository or outside it.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub executables: Vec<PathIndex>,
    /// The package versions the task's `node_modules` reads resolved to.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub resolutions: Vec<PackageResolution>,
    /// The paths outside the repository and `node_modules` that the task
    /// touched, such as system files and the toolchain.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub outside: Vec<PathIndex>,
    /// The fingerprints of the `package.json` files the task read, which let a
    /// later run compare what matters of a manifest without the old text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub manifests: Vec<ManifestRead>,
    /// The directories among `listings` whose every entry had a read, listing
    /// or probe below it when the task ran, so that a new entry is a change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub whole_listings: Vec<PathIndex>,
}

#[cfg(test)]
mod format_tests;

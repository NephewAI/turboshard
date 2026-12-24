//! The stored form of one task run's trace: interned paths and the lists that
//! index into them.

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskHash, TaskKey};

use super::blob::BlobId;
use super::key::WeakKey;
use super::link_read::LinkRead;
use super::runner_manifest::RunnerManifest;

/// # Trace Format Version
///
/// The version of the stored trace format, so that a reader can refuse a trace
/// it does not understand.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub enum TraceVersion {
    /// The format whose links account for every package that the task loaded.
    #[serde(rename = "4")]
    Four,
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
    /// The key that groups the traces of the same command; `None` when turbo
    /// recorded no definition hash for the task.
    pub weak_key: Option<WeakKey>,
    /// The key that groups the traces of the same command with the same
    /// installed dependencies on any architecture; `None` when there is no
    /// weak key either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portable_key: Option<WeakKey>,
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
/// into the links that lead to what was read. A task that read outside the
/// repository leaves no usable trace, so nothing here names such a path.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::TraceJson;
///
/// let text = r#"{"version":"4","identity":{"task":"app#test",
///     "task_hash":null,"weak_key":null,"run":7,"attempt":1,
///     "shard":"linux-1"},"paths":["src/a.ts"],
///     "reads":[[0,"e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"]],
///     "listings":[],"absent":[],"executables":[]}"#;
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
    /// The repository directories in which the task only looked up names, with
    /// the names of their files and of the directories that have a dot in
    /// theirs. The task opened every other directory that it looked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub searched: Vec<DirectoryListing>,
    /// The repository paths the task probed and found missing.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub absent: Vec<PathIndex>,
    /// The directories the task listed that git ignores, and the names git
    /// ignores in them, which `listings` leaves out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub hidden: Vec<PathIndex>,
    /// The pnpm links the task looked through. They lead to every package that
    /// the task loaded, or one of them is the whole lockfile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub links: Vec<LinkRead>,
    /// The root `package.json` as the program that runs the task's script read
    /// it for itself, or `None` when it did not. A read of the file by anything
    /// else is in `reads`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runner_manifest: Option<RunnerManifest>,
    /// The programs of the repository that the task ran.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub executables: Vec<PathIndex>,
}

#[cfg(test)]
mod format_tests;

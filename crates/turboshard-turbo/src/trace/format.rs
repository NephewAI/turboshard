//! The stored form of one task run's trace: interned paths and the lists that
//! index into them.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use gix_hash::ObjectId;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use turboshard_plan::{RunAttempt, RunId, ShardName, TaskHash, TaskKey};

use super::access::AccessLog;
use super::key::WeakKey;
use super::paths::{PackageResolution, RepoPath};

/// # Trace Format Version
///
/// The version of the stored trace format, so that a reader can refuse a trace
/// it does not understand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
pub enum TraceVersion {
    /// The first format.
    #[serde(rename = "1")]
    One,
}

/// # Interned Path Index
///
/// The position of a path in a trace's path table.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct PathIndex(u32);

/// # Git Blob Identifier
///
/// The id that git gives the content of a file, or the target of a symbolic
/// link: the SHA-1 of `blob <length>`, a NUL, then the bytes.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct BlobId(
    #[generator(produce::<[u8; 20]>().map_gen(ObjectId::from))] pub(crate) ObjectId,
);

impl std::fmt::Display for BlobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for BlobId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for BlobId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        ObjectId::from_hex(text.as_bytes())
            .map(Self)
            .map_err(de::Error::custom)
    }
}

/// # Read File Entry
///
/// A file the task read, with the blob id its content had when the task
/// started to read it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
pub struct FileRead(pub PathIndex, pub BlobId);

/// # Listed Directory Entry
///
/// A directory the task listed, with the names it held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
pub struct DirectoryListing(
    pub PathIndex,
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<PathIndex>,
);

/// # Trace Identity
///
/// Which run of which task a trace records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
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
/// use turboshard_turbo::Trace;
///
/// let trace: Trace = serde_json::from_str(
///     r#"{"version":"1","identity":{"task":"app#test","task_hash":null,
///        "weak_key":null,"run":7,"attempt":1,"shard":"linux-1"},
///        "paths":["src/a.ts"],"reads":[[0,"e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"]],
///        "listings":[],"absent":[],"executables":[],"resolutions":[],"outside":[]}"#,
/// ).unwrap();
/// assert_eq!(trace.read_files().count(), 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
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
}

impl Trace {
    /// # Find Interned Path
    ///
    /// Returns the path that `index` stands for, or `None` when the trace's
    /// table has no such entry.
    #[must_use]
    pub fn find_path(&self, index: PathIndex) -> Option<&str> {
        self.paths
            .get(usize::try_from(index.0).ok()?)
            .map(String::as_str)
    }

    /// # Read Files
    ///
    /// Lists the repository files the task read with their blob ids, skipping
    /// any entry whose path the table lacks.
    pub fn read_files(&self) -> impl Iterator<Item = (&str, &BlobId)> {
        self.reads
            .iter()
            .filter_map(|FileRead(path, blob)| Some((self.find_path(*path)?, blob)))
    }

    /// # Listed Directories
    ///
    /// Lists the directories the task listed with the names each held.
    pub fn listed_directories(&self) -> impl Iterator<Item = (&str, Vec<&str>)> {
        self.listings.iter().filter_map(|DirectoryListing(path, names)| {
            let names = names.iter().filter_map(|name| self.find_path(*name));
            Some((self.find_path(*path)?, names.collect()))
        })
    }

    /// # Absent Paths
    ///
    /// Lists the repository paths the task probed and found missing.
    pub fn absent_paths(&self) -> impl Iterator<Item = &str> {
        self.absent.iter().filter_map(|path| self.find_path(*path))
    }

    /// # Executed Programs
    ///
    /// Lists the programs the task ran.
    pub fn executed_programs(&self) -> impl Iterator<Item = &str> {
        self.executables
            .iter()
            .filter_map(|path| self.find_path(*path))
    }

    /// # Outside Paths
    ///
    /// Lists the paths outside the repository that the task touched.
    pub fn outside_paths(&self) -> impl Iterator<Item = &str> {
        self.outside.iter().filter_map(|path| self.find_path(*path))
    }

    /// # Encode Trace
    ///
    /// Writes the trace as compact JSON.
    pub fn encode_trace(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// # Decode Trace
    ///
    /// Reads a trace back from the JSON that `encode_trace` wrote.
    pub fn decode_trace(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

/// Builds a trace from an access log, interning each path once.
#[derive(Debug)]
pub(crate) struct TraceBuilder {
    /// The paths interned so far.
    table: PathTable,
    /// The identity the trace gets.
    identity: TraceIdentity,
}

impl TraceBuilder {
    /// Starts the trace of the run `identity` names.
    pub(crate) fn new(identity: TraceIdentity) -> Self {
        Self {
            table: PathTable::default(),
            identity,
        }
    }

    /// Interns every path of `paths`.
    fn intern_all(&mut self, paths: &BTreeSet<String>) -> Vec<PathIndex> {
        paths.iter().map(|path| self.table.intern_path(path)).collect()
    }

    /// Builds the trace of `log`, with `reads` as the files it read and their
    /// blob ids.
    pub(crate) fn build_trace(mut self, log: &AccessLog, reads: Vec<(RepoPath, BlobId)>) -> Trace {
        let reads = reads
            .into_iter()
            .map(|(path, blob)| FileRead(self.table.intern_path(&path.0), blob))
            .collect();
        let listings = log
            .listings
            .iter()
            .map(|(path, names)| {
                let names = names.iter().map(|name| self.table.intern_path(name));
                let names = names.collect();
                DirectoryListing(self.table.intern_path(&path.0), names)
            })
            .collect();
        let absent = self.intern_all(&log.absent);
        let executables = self.intern_all(&log.executables);
        let outside = self.intern_all(&log.outside);
        Trace {
            version: TraceVersion::One,
            identity: self.identity,
            paths: self.table.into_paths(),
            reads,
            listings,
            absent,
            executables,
            resolutions: log.resolutions.iter().cloned().collect(),
            outside,
        }
    }
}

/// The text of one interned path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct InternedPath(String);

/// The paths a trace holds, each stored once.
#[derive(Debug, Default)]
pub(crate) struct PathTable {
    /// The interned paths in the order they were first seen.
    paths: Vec<String>,
    /// Where each interned path sits.
    seen: BTreeMap<InternedPath, PathIndex>,
}

impl PathTable {
    /// Stores `path` if it is new, and returns where it sits.
    pub(crate) fn intern_path(&mut self, path: &str) -> PathIndex {
        let next = PathIndex(u32::try_from(self.paths.len()).unwrap_or(u32::MAX));
        let index = *self.seen.entry(InternedPath(path.to_owned())).or_insert(next);
        if index == next {
            self.paths.push(path.to_owned());
        }
        index
    }

    /// Gives the interned paths, in index order.
    pub(crate) fn into_paths(self) -> Vec<String> {
        self.paths
    }
}

#[cfg(test)]
mod format_tests;

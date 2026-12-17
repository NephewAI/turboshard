//! Turns a task's access log into its trace, and finds the hazards that make
//! the trace unfit to upload.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, Metadata};
use std::io::Read;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use bolero_generator::TypeGenerator;
use gix_hash::{Kind, ObjectId};
use serde::{Deserialize, Serialize};
use turboshard_plan::{TaskHash, TaskKey};

use super::key::{TaskBasis, WeakKey};
use super::paths::RepoPath;
use super::access::{AccessLog, FileStamp};
use super::format::{BlobId, Trace, TraceBuilder, TraceIdentity};

/// # Trace Hazard
///
/// A reason that a trace cannot be trusted to stand for what the task reads.
/// A trace with any hazard is not uploaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator)]
pub enum Hazard {
    /// The task's command failed.
    TaskFailed,
    /// The task ran more than once in the run.
    TaskRetried,
    /// A file or directory the task read changed between its first sight and the
    /// end of the task; the path is repository-relative.
    InputChanged(String),
    /// The task opened a path git tracks for writing; the path is
    /// repository-relative.
    WroteTracked(String),
    /// A call's path could not be read, so the trace may miss an input.
    Incomplete,
    /// The run summary gave no command or definition, so no weak key exists.
    Unkeyed,
}

/// # Recorded Trace
///
/// A trace with the hazards found while recording it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedTrace {
    /// The trace.
    pub trace: Trace,
    /// The hazards; empty when the trace is fit to upload.
    pub hazards: Vec<Hazard>,
}

impl RecordedTrace {
    /// # Trace Is Uploadable
    ///
    /// Whether the trace has no hazard.
    #[must_use]
    pub fn is_uploadable(&self) -> bool {
        self.hazards.is_empty()
    }

    /// Adds the retry hazard when the task's command spawned more than once.
    pub(super) fn mark_retries(mut self, spawns: &BTreeMap<TaskKey, usize>) -> Self {
        let retried = spawns
            .get(&self.trace.identity.task)
            .is_some_and(|count| *count > 1);
        if retried {
            self.hazards.push(Hazard::TaskRetried);
        }
        self
    }

    /// # Complete Trace Identity
    ///
    /// Adds what the run summary says of the task: its hash, and from its
    /// command and definition the weak key. A task the summary lacks, or one
    /// with no command, is marked unkeyed, which makes it not uploadable.
    #[must_use]
    pub fn complete_identity(
        mut self,
        task_hash: Option<TaskHash>,
        basis: Option<&TaskBasis>,
    ) -> Self {
        self.trace.identity.task_hash = task_hash;
        self.trace.identity.weak_key = basis.map(WeakKey::derive_weak_key);
        if basis.is_none() {
            self.hazards.push(Hazard::Unkeyed);
        }
        self
    }
}

/// Finishes the traces of the repository at `root`.
#[derive(Debug, Clone)]
pub(crate) struct TraceFinisher {
    /// The repository root.
    root: PathBuf,
}

impl TraceFinisher {
    /// Creates the finisher of the repository at `root`.
    pub(crate) const fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Builds the trace of the task whose touches are in `log`, checking each
    /// recorded input against the file system as it is now.
    pub(crate) fn finish_trace(
        &self,
        log: &AccessLog,
        succeeded: bool,
        identity: TraceIdentity,
    ) -> RecordedTrace {
        let written = self.find_tracked(&log.written);
        let changed = self.find_changed(log);
        let failed = (!succeeded).then_some(Hazard::TaskFailed);
        let incomplete = (log.unreadable > 0).then_some(Hazard::Incomplete);
        let (trace, unreadable) = self.build_trace(log, identity);
        let inputs: BTreeSet<String> = changed.into_iter().chain(unreadable).collect();
        let hazards = failed
            .into_iter()
            .chain(incomplete)
            .chain(written.into_iter().map(Hazard::WroteTracked))
            .chain(inputs.into_iter().map(Hazard::InputChanged))
            .collect();
        RecordedTrace { trace, hazards }
    }

    /// Lists the paths of the log that changed since first sight.
    fn find_changed(&self, log: &AccessLog) -> BTreeSet<String> {
        let files = log
            .files
            .iter()
            .filter(|(path, _)| !log.written.contains(&path.0))
            .filter(|(path, stamp)| self.has_file_changed(path, stamp))
            .map(|(path, _)| path.0.clone());
        let listings = log
            .listings
            .iter()
            .filter(|(path, names)| list_names(&self.root.join(path)).as_ref() != Some(*names))
            .map(|(path, _)| path.0.clone());
        files.chain(listings).collect()
    }

    /// Whether the file's size or status-change time differs from the stamp, or
    /// the file is gone.
    fn has_file_changed(&self, path: &RepoPath, stamp: &FileStamp) -> bool {
        std::fs::symlink_metadata(self.root.join(path))
            .map_or(true, |meta| FileStamp::stamp_metadata(&meta) != *stamp)
    }

    /// Lists the written paths that git tracks. When git cannot answer, every
    /// written path counts, as a hazard is safer than a silent write.
    fn find_tracked(&self, written: &BTreeSet<String>) -> BTreeSet<String> {
        if written.is_empty() {
            return BTreeSet::new();
        }
        let listed = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["ls-files", "-z", "--"])
            .args(written)
            .output()
            .ok()
            .filter(|output| output.status.success());
        listed.map_or_else(
            || written.clone(),
            |output| {
                output
                    .stdout
                    .split(|byte| *byte == 0)
                    .filter(|name| !name.is_empty())
                    .map(|name| String::from_utf8_lossy(name).into_owned())
                    .filter(|name| written.contains(name))
                    .collect()
            },
        )
    }

    /// Builds the trace of the log, and lists the files whose content could
    /// not be hashed.
    fn build_trace(&self, log: &AccessLog, identity: TraceIdentity) -> (Trace, Vec<String>) {
        let (hashed, unreadable): (Vec<_>, Vec<_>) = log
            .files
            .keys()
            .filter(|path| !log.written.contains(&path.0))
            .map(|path| (path.clone(), hash_blob(&self.root.join(path))))
            .partition(|(_, blob)| blob.is_ok());
        let reads = hashed
            .into_iter()
            .filter_map(|(path, blob)| Some((path, blob.ok()?)))
            .collect();
        let unreadable = unreadable.into_iter().map(|(path, _)| path.0).collect();
        (TraceBuilder::new(identity).build_trace(log, reads), unreadable)
    }
}

impl FileStamp {
    /// Takes the stamp of a file's metadata.
    pub(crate) fn stamp_metadata(meta: &Metadata) -> Self {
        Self {
            size: meta.len(),
            changed_seconds: meta.ctime(),
            changed_nanos: meta.ctime_nsec(),
        }
    }
}

/// Lists the sorted names in a directory, or `None` when it cannot be read.
pub(crate) fn list_names(directory: &Path) -> Option<Vec<String>> {
    let entries = std::fs::read_dir(directory).ok()?;
    let mut names = entries
        .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    names.sort();
    Some(names)
}

/// Computes the blob id git gives the file, or the target of the link, at
/// `path`.
fn hash_blob(path: &Path) -> std::io::Result<BlobId> {
    let meta = std::fs::symlink_metadata(path)?;
    let mut hasher = gix_hash::hasher(Kind::Sha1);
    if meta.file_type().is_symlink() {
        let target = std::fs::read_link(path)?;
        let bytes = target.as_os_str().as_bytes();
        hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
        hasher.update(bytes);
    } else {
        hasher.update(format!("blob {}\0", meta.len()).as_bytes());
        let mut file = File::open(path)?;
        let mut chunk = vec![0u8; 64 * 1024];
        loop {
            let read = file.read(&mut chunk)?;
            match chunk.get(..read).filter(|bytes| !bytes.is_empty()) {
                Some(bytes) => hasher.update(bytes),
                None => break,
            }
        }
    }
    let id: ObjectId = hasher
        .try_finalize()
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(BlobId(id))
}

#[cfg(test)]
mod finish_tests;

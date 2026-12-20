//! Builds a trace from an access log, interning each path once.

use std::collections::{BTreeMap, BTreeSet};

use super::access::AccessLog;
use super::blob::BlobId;
use super::format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace, TraceIdentity,
    TraceVersion,
};
use super::manifest::ManifestFingerprint;
use super::paths::RepoPath;

/// The files a task read: each with its blob id, and the manifests among them
/// with their fingerprints.
#[derive(Debug, Default)]
pub(crate) struct ReadFiles {
    /// The files and their blob ids.
    pub(crate) blobs: Vec<(RepoPath, BlobId)>,
    /// The manifests and their fingerprints.
    pub(crate) manifests: Vec<(RepoPath, ManifestFingerprint)>,
    /// The listed directories that were read through, as the finisher found.
    pub(crate) whole_listings: BTreeSet<String>,
}

/// The read files of a trace, as entries of its path table.
struct InternedFiles {
    /// The files and their blob ids.
    reads: Vec<FileRead>,
    /// The manifests and their fingerprints.
    manifests: Vec<ManifestRead>,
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
        paths
            .iter()
            .map(|path| self.table.intern_path(path))
            .collect()
    }

    /// Interns the files the task read and the manifests among them.
    fn intern_files(&mut self, files: ReadFiles) -> InternedFiles {
        let reads = files
            .blobs
            .into_iter()
            .map(|(path, blob)| FileRead(self.table.intern_path(&path.0), blob))
            .collect();
        let manifests = files
            .manifests
            .into_iter()
            .map(|(path, print)| {
                ManifestRead(self.table.intern_path(&path.0), print)
            })
            .collect();
        InternedFiles { reads, manifests }
    }

    /// Builds the trace of `log`, with `files` as the files it read.
    pub(crate) fn build_trace(
        mut self,
        log: &AccessLog,
        files: ReadFiles,
    ) -> Trace {
        let whole_listings = self.intern_all(&files.whole_listings);
        let InternedFiles { reads, manifests } = self.intern_files(files);
        let listings = log
            .listings
            .iter()
            .map(|(path, names)| {
                let names =
                    names.iter().map(|name| self.table.intern_path(name));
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
            manifests,
            whole_listings,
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
        let next = PathIndex::at_position(self.paths.len());
        let key = InternedPath(path.to_owned());
        let index = *self.seen.entry(key).or_insert(next);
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
mod builder_tests;

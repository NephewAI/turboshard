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

    /// Builds the trace of `log`, with `reads` as the files it read and their
    /// blob ids.
    pub(crate) fn build_trace(
        mut self,
        log: &AccessLog,
        reads: Vec<(RepoPath, BlobId)>,
        manifests: Vec<(RepoPath, ManifestFingerprint)>,
    ) -> Trace {
        let manifests = manifests
            .into_iter()
            .map(|(path, print)| {
                ManifestRead(self.table.intern_path(&path.0), print)
            })
            .collect();
        let reads = reads
            .into_iter()
            .map(|(path, blob)| FileRead(self.table.intern_path(&path.0), blob))
            .collect();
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

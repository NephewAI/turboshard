//! Builds a trace from an access log, interning each path once.

use std::collections::{BTreeMap, BTreeSet};

use super::access::AccessLog;
use super::blob::BlobId;
use super::format::{
    DirectoryListing, FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
use super::link_read::LinkRead;
use super::paths::RepoPath;

/// What a trace holds that the commit's files do not show.
#[derive(Debug, Default)]
pub(crate) struct TraceExtras {
    /// The listed paths that git ignores, and the paths the task wrote.
    pub(crate) hidden: BTreeSet<String>,
    /// The links looked through.
    pub(crate) links: BTreeSet<LinkRead>,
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

    /// Interns the files the task read.
    fn intern_files(
        &mut self,
        files: Vec<(RepoPath, BlobId)>,
    ) -> Vec<FileRead> {
        files
            .into_iter()
            .map(|(path, blob)| FileRead(self.table.intern_path(&path.0), blob))
            .collect()
    }

    /// Interns the listings of the directories that the task listed, or of
    /// those in which it only looked up names when `searched` is true.
    fn intern_listings(
        &mut self,
        log: &AccessLog,
        searched: bool,
    ) -> Vec<DirectoryListing> {
        log.listings
            .iter()
            .filter(|(path, _)| log.searched.contains(*path) == searched)
            .map(|(path, names)| {
                let names =
                    names.iter().map(|name| self.table.intern_path(name));
                let names = names.collect();
                DirectoryListing(self.table.intern_path(&path.0), names)
            })
            .collect()
    }

    /// Builds the trace of `log`, with `files` as the files it read.
    pub(crate) fn build_trace(
        mut self,
        log: &AccessLog,
        files: Vec<(RepoPath, BlobId)>,
        extras: &TraceExtras,
    ) -> Trace {
        let reads = self.intern_files(files);
        let listings = self.intern_listings(log, false);
        let searched = self.intern_listings(log, true);
        let absent = self.intern_all(&log.absent);
        let hidden = self.intern_all(&extras.hidden);
        let executables = self.intern_all(&log.executables);
        Trace {
            version: TraceVersion::Three,
            identity: self.identity,
            paths: self.table.into_paths(),
            reads,
            listings,
            searched,
            absent,
            hidden,
            links: extras.links.iter().cloned().collect(),
            runner_manifest: log
                .runner
                .as_ref()
                .map(|read| read.manifest.clone()),
            executables,
            resolutions: log.resolutions.iter().cloned().collect(),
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

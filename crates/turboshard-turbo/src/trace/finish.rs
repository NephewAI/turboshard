//! Turns a task's access log into its trace, and finds the hazards that make
//! the trace unfit to upload.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::access::AccessLog;
use super::blob::BlobId;
use super::builder::{ReadFiles, TraceBuilder};
use super::format::{Trace, TraceIdentity};
use super::hazard::{Hazard, RecordedTrace};
use super::listings::ListingCheck;
use super::manifest::ManifestFingerprint;
use super::paths::RepoPath;
use super::probe::FileStamp;
use super::tracked::TrackedPaths;
use super::tracked_index::TrackedIndex;

/// Finishes the traces of the repository at `root`.
#[derive(Debug, Clone)]
pub(crate) struct TraceFinisher {
    /// The repository root.
    root: PathBuf,
    /// The tracked files, shared by every task's finish.
    index: TrackedIndex,
}

impl TraceFinisher {
    /// Creates the finisher of the repository at `root`.
    pub(crate) fn new(root: PathBuf) -> Self {
        let index = TrackedIndex::new(root.clone());
        Self { root, index }
    }

    /// Builds the trace of the task whose touches are in `log`, checking each
    /// recorded input against the file system as it is now.
    pub(crate) fn finish_trace(
        &self,
        log: &AccessLog,
        succeeded: bool,
        identity: TraceIdentity,
    ) -> RecordedTrace {
        let head = self.index.read_current();
        let head = head.as_deref();
        let tracked = TrackedPaths {
            root: &self.root,
            head,
        };
        let written = tracked.find_tracked(&log.written);
        let listings = ListingCheck::read_listings(&self.root, head, log);
        let log = &tracked.drop_created(&listings.drop_ignored(log));
        let changed = self
            .find_changed_files(log)
            .into_iter()
            .chain(listings.find_changed(log))
            .collect::<BTreeSet<String>>();
        let log = &log.with_tracked_listings(head);
        let failed = (!succeeded).then_some(Hazard::TaskFailed);
        let (trace, unreadable) = self.build_trace(log, identity);
        let inputs: BTreeSet<String> = changed
            .into_iter()
            .chain(unreadable)
            .filter(|path| !listings.is_ignored(path))
            .collect();
        let hazards = failed
            .into_iter()
            .chain(log.list_hazards())
            .chain(written.into_iter().map(Hazard::WroteTracked))
            .chain(inputs.into_iter().map(Hazard::InputChanged))
            .collect();
        RecordedTrace { trace, hazards }
    }

    /// Lists the files of the log that changed since first sight.
    fn find_changed_files(&self, log: &AccessLog) -> BTreeSet<String> {
        log.files
            .iter()
            .filter(|(path, _)| !log.written.contains(&path.0))
            .filter(|(path, stamp)| self.has_file_changed(path, stamp))
            .map(|(path, _)| path.0.clone())
            .collect()
    }

    /// Whether the file's size or status-change time differs from the stamp,
    /// or the file is gone.
    fn has_file_changed(&self, path: &RepoPath, stamp: &FileStamp) -> bool {
        std::fs::symlink_metadata(self.root.join(path))
            .map_or(true, |meta| FileStamp::stamp_metadata(&meta) != *stamp)
    }
    /// Builds the trace of the log, and lists the files whose content could
    /// not be hashed.
    fn build_trace(
        &self,
        log: &AccessLog,
        identity: TraceIdentity,
    ) -> (Trace, Vec<String>) {
        let (hashed, unreadable): (Vec<_>, Vec<_>) = log
            .files
            .keys()
            .filter(|path| !log.written.contains(&path.0))
            .map(|path| {
                (path.clone(), BlobId::hash_path(&self.root.join(path)))
            })
            .partition(|(_, blob)| blob.is_ok());
        let blobs: Vec<(RepoPath, BlobId)> = hashed
            .into_iter()
            .filter_map(|(path, blob)| Some((path, blob.ok()?)))
            .collect();
        let manifests = ManifestFingerprint::read_files(&self.root, &blobs);
        let whole_listings = log.find_whole_listings(&self.root);
        let files = ReadFiles {
            blobs,
            manifests,
            whole_listings,
        };
        let unreadable = unreadable.into_iter().map(|(path, _)| path.0);
        (
            TraceBuilder::new(identity).build_trace(log, files),
            unreadable.collect(),
        )
    }
}

#[cfg(test)]
mod finish_tests;

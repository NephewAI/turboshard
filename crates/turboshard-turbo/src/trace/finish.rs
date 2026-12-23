//! Turns a task's access log into its trace, and finds the hazards that make
//! the trace unfit to upload.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use super::access::AccessLog;
use super::blob::BlobId;
use super::builder::{TraceBuilder, TraceExtras};
use super::format::{Trace, TraceIdentity};
use super::hazard::{Hazard, RecordedTrace};
use super::installed_lock::InstalledLock;
use super::listings::ListingCheck;
use super::paths::RepoPath;
use super::recorded_links::RecordedLinks;
use super::tracked::TrackedPaths;
use super::tracked_index::TrackedIndex;

/// Finishes the traces of the repository at `root`.
#[derive(Debug, Clone)]
pub(crate) struct TraceFinisher {
    /// The repository root.
    pub(super) root: PathBuf,
    /// The tracked files, shared by every task's finish.
    index: TrackedIndex,
    /// The installed lockfile, read when the first task finishes.
    lock: Arc<OnceLock<Option<InstalledLock>>>,
}

impl TraceFinisher {
    /// Creates the finisher of the repository at `root`.
    pub(crate) fn new(root: PathBuf) -> Self {
        let index = TrackedIndex::new(root.clone());
        let lock = Arc::default();
        Self { root, index, lock }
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
        let (extras, unlinked) = self.find_extras(log, &listings);
        let log = &tracked.drop_created(&listings.drop_ignored(log));
        let changed = self.find_changes(log, &listings);
        let log = &log
            .with_tracked_listings(head)
            .keep_searched_names(&self.root);
        let failed = (!succeeded).then_some(Hazard::TaskFailed);
        let (trace, unreadable) = self.build_trace(log, identity, &extras);
        let inputs: BTreeSet<String> = changed
            .into_iter()
            .chain(unreadable)
            .filter(|path| !listings.is_ignored(path))
            .collect();
        let hazards = failed
            .into_iter()
            .chain(log.list_hazards())
            .chain(written.into_iter().map(Hazard::WroteTracked))
            .chain(unlinked)
            .chain(inputs.into_iter().map(Hazard::InputChanged))
            .collect();
        RecordedTrace { trace, hazards }
    }

    /// Lists what the trace holds that the commit's files do not show, and
    /// the hazards of the links the lockfile cannot answer for.
    fn find_extras(
        &self,
        log: &AccessLog,
        listings: &ListingCheck,
    ) -> (TraceExtras, Vec<Hazard>) {
        let read = || InstalledLock::read_installed(&self.root);
        let has_loaded = !log.links.is_empty() || !log.resolutions.is_empty();
        let lock = has_loaded
            .then(|| self.lock.get_or_init(read).as_ref())
            .flatten();
        let looked = RecordedLinks::record_links(lock, &self.root, &log.links)
            .with_unexplained(lock, &log.resolutions);
        let seen = log.keep_searched_names(&self.root);
        let mut hidden = listings.list_hidden(&seen);
        hidden.extend(log.written.iter().cloned());
        let extras = TraceExtras {
            hidden,
            links: looked.links,
        };
        let unlinked = looked.unanswered.into_iter();
        (extras, unlinked.map(Hazard::UnansweredLink).collect())
    }

    /// Builds the trace of the log, and lists the files whose content could
    /// not be hashed.
    fn build_trace(
        &self,
        log: &AccessLog,
        identity: TraceIdentity,
        extras: &TraceExtras,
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
        let unreadable = unreadable.into_iter().map(|(path, _)| path.0);
        (
            TraceBuilder::new(identity).build_trace(log, blobs, extras),
            unreadable.collect(),
        )
    }
}

#[cfg(test)]
mod finish_tests;

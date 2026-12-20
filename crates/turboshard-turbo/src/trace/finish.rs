//! Turns a task's access log into its trace, and finds the hazards that make
//! the trace unfit to upload.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::access::AccessLog;
use super::blob::BlobId;
use super::builder::{ReadFiles, TraceBuilder};
use super::format::{Trace, TraceIdentity};
use super::ignored::{find_ignored, join_child};
use super::hazard::{Hazard, RecordedTrace};
use super::manifest::{MANIFEST_FILE, ManifestFingerprint};
use super::paths::RepoPath;
use super::probe::{FileStamp, Probe};

/// The names each listed directory holds now, or `None` where the directory
/// cannot be read.
#[derive(Debug, Default)]
struct CurrentListings(BTreeMap<RepoPath, DirectoryNames>);

/// The sorted names in a directory, or `None` when it cannot be read.
#[derive(Debug)]
struct DirectoryNames(Option<Vec<String>>);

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
        let current = self.read_current_listings(log);
        let ignored = self.find_ignored_names(log, &current);
        let log = &log.without_ignored(&ignored);
        let changed = self.find_changed(log, &current, &ignored);
        let failed = (!succeeded).then_some(Hazard::TaskFailed);
        let incomplete = (log.unreadable > 0).then_some(Hazard::Incomplete);
        let (trace, unreadable) = self.build_trace(log, identity);
        let inputs: BTreeSet<String> =
            changed.into_iter().chain(unreadable).collect();
        let hazards = failed
            .into_iter()
            .chain(incomplete)
            .chain(written.into_iter().map(Hazard::WroteTracked))
            .chain(inputs.into_iter().map(Hazard::InputChanged))
            .collect();
        RecordedTrace { trace, hazards }
    }

    /// Lists the names each listed directory holds now, or `None` where the
    /// directory cannot be read.
    fn read_current_listings(
        &self,
        log: &AccessLog,
    ) -> CurrentListings {
        CurrentListings(
            log.listings
                .keys()
                .map(|path| {
                    (
                        path.clone(),
                        DirectoryNames(Probe::list_names(&self.root.join(path))),
                    )
                })
                .collect(),
        )
    }

    /// Asks git which of the names, listed at first sight or now, it ignores.
    fn find_ignored_names(
        &self,
        log: &AccessLog,
        current: &CurrentListings,
    ) -> BTreeSet<String> {
        let now = current
            .0
            .iter()
            .filter_map(|(path, names)| Some((path, names.0.as_ref()?)));
        let before = log.listings.iter();
        let candidates = before
            .chain(now)
            .flat_map(|(path, names)| {
                names.iter().map(|name| join_child(&path.0, name))
            })
            .collect();
        find_ignored(&self.root, &candidates)
    }

    /// Lists the paths of the log that changed since first sight, comparing
    /// directory names without the ignored ones.
    fn find_changed(
        &self,
        log: &AccessLog,
        current: &CurrentListings,
        ignored: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        let files = log
            .files
            .iter()
            .filter(|(path, _)| !log.written.contains(&path.0))
            .filter(|(path, stamp)| self.has_file_changed(path, stamp))
            .map(|(path, _)| path.0.clone());
        let listings = log
            .listings
            .iter()
            .filter(|(path, names)| {
                let now = current.0.get(*path).and_then(|names| names.0.as_ref());
                let now = now.map(|now| {
                    AccessLog::keep_unignored(&path.0, now, ignored)
                });
                now.as_ref() != Some(*names)
            })
            .map(|(path, _)| path.0.clone());
        files.chain(listings).collect()
    }

    /// Whether the file's size or status-change time differs from the stamp,
    /// or the file is gone.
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

    /// Fingerprints each manifest among the read files.
    fn fingerprint_manifests(
        &self,
        reads: &[(RepoPath, BlobId)],
    ) -> Vec<(RepoPath, ManifestFingerprint)> {
        reads
            .iter()
            .filter(|(path, _)| {
                path.0.rsplit('/').next() == Some(MANIFEST_FILE)
            })
            .filter_map(|(path, _)| {
                let bytes = std::fs::read(self.root.join(path)).ok()?;
                Some((path.clone(), ManifestFingerprint::read_manifest(&bytes)?))
            })
            .collect()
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
        let manifests = self.fingerprint_manifests(&blobs);
        let files = ReadFiles { blobs, manifests };
        let unreadable = unreadable.into_iter().map(|(path, _)| path.0);
        (
            TraceBuilder::new(identity).build_trace(log, files),
            unreadable.collect(),
        )
    }
}

#[cfg(test)]
mod finish_tests;

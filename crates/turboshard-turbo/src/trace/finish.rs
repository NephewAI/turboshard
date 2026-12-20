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
        let listings = ListingCheck::read_listings(&self.root, log);
        let log = &listings.drop_ignored(log);
        let changed = self
            .find_changed_files(log)
            .into_iter()
            .chain(listings.find_changed(log))
            .collect::<BTreeSet<String>>();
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

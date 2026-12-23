//! Finds what changed under a task while it ran.

use std::collections::BTreeSet;

use super::access::AccessLog;
use super::finish::TraceFinisher;
use super::listings::ListingCheck;
use super::paths::RepoPath;
use super::probe::FileStamp;
use super::runner_manifest::ROOT_MANIFEST;

impl TraceFinisher {
    /// Lists the files and listings that changed while the task ran.
    pub(super) fn find_changes(
        &self,
        log: &AccessLog,
        listings: &ListingCheck,
    ) -> BTreeSet<String> {
        let files = self.find_changed_files(log).into_iter();
        files.chain(listings.find_changed(log)).collect()
    }

    /// Lists the files of the log that changed since first sight.
    fn find_changed_files(&self, log: &AccessLog) -> BTreeSet<String> {
        let manifest = RepoPath(ROOT_MANIFEST.to_owned());
        let runner = log.runner.iter().map(|read| (&manifest, &read.stamp));
        log.files
            .iter()
            .chain(runner)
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
}

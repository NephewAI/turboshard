//! Asks git which paths it tracks and drops what a task made itself from an
//! access log.

use std::collections::BTreeSet;
use std::path::Path;

use super::access::AccessLog;
use super::paths::RepoPath;

/// # Tracked Paths
///
/// The repository at `root`, asked which of a task's paths git tracks.
pub(super) struct TrackedPaths<'a> {
    /// The repository root.
    pub(super) root: &'a Path,
}

impl TrackedPaths<'_> {
    /// Returns the log without the listings of directories that the task made
    /// and that hold nothing git tracks, without the untracked files it made,
    /// which no checkout has, and without what it made outside the repository.
    pub(super) fn drop_created(&self, log: &AccessLog) -> AccessLog {
        let made: BTreeSet<String> = log
            .files
            .keys()
            .filter(|path| self.is_created(log, &path.0))
            .map(|path| path.0.clone())
            .collect();
        let tracked = self.find_tracked(&made);
        let files = log
            .files
            .iter()
            .filter(|(path, _)| {
                !made.contains(&path.0) || tracked.contains(&path.0)
            })
            .map(|(path, stamp)| (path.clone(), stamp.clone()))
            .collect();
        let listings = log
            .listings
            .iter()
            .filter(|(path, _)| {
                !self.is_created(log, &path.0) || self.has_tracked_entries(path)
            })
            .map(|(path, names)| (path.clone(), names.clone()))
            .collect();
        AccessLog {
            files,
            listings,
            outside: log.outside.keep_reads(|path| !self.is_created(log, path)),
            ..log.clone()
        }
    }

    /// Whether the path, relative to the root or absolute, was missing at
    /// first sight or came into being after the task started.
    fn is_created(&self, log: &AccessLog, path: &str) -> bool {
        let born = std::fs::symlink_metadata(self.root.join(path))
            .and_then(|meta| meta.created())
            .ok();
        log.absent.contains(path)
            || born
                .zip(log.started)
                .is_some_and(|(born, start)| born >= start)
    }

    /// Whether git tracks anything in the directory; when git cannot say,
    /// it does.
    fn has_tracked_entries(&self, path: &RepoPath) -> bool {
        std::process::Command::new("git")
            .arg("-C")
            .arg(self.root)
            .args(["ls-files", "-z", "--"])
            .arg(&path.0)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .is_none_or(|output| !output.stdout.is_empty())
    }

    /// Lists the written paths that git tracks. When git cannot answer, every
    /// written path counts, as a hazard is safer than a silent write.
    pub(super) fn find_tracked(
        &self,
        written: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        if written.is_empty() {
            return BTreeSet::new();
        }
        let listed = std::process::Command::new("git")
            .arg("-C")
            .arg(self.root)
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
}

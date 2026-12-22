//! The snapshot of git's index that the finishing tasks share.

use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use super::head::GitHead;
use super::probe::FileStamp;

/// The inode and stamp of an index file, one of which changes whenever git
/// rewrites it.
type IndexStamp = (u64, FileStamp);

/// The files read, with the stamp the index had then.
type IndexSnapshot = (IndexStamp, Arc<GitHead>);

/// # Tracked Index
///
/// The tracked files of the repository at `root`, read once for every version
/// of git's index. Clones share the snapshot.
#[derive(Debug, Clone)]
pub(super) struct TrackedIndex {
    /// The repository root.
    root: PathBuf,
    /// The index file, or `None` when git names none.
    file: Arc<OnceLock<Option<PathBuf>>>,
    /// The last snapshot, with the stamp the index had when it was read.
    read: Arc<Mutex<Option<IndexSnapshot>>>,
}

impl TrackedIndex {
    /// Creates the snapshot of the repository at `root`, not yet read.
    pub(super) fn new(root: PathBuf) -> Self {
        Self {
            root,
            file: Arc::default(),
            read: Arc::default(),
        }
    }

    /// Gives the files the index tracks now, reading them again only when the
    /// index file changed; `None` when git cannot read them.
    pub(super) fn read_current(&self) -> Option<Arc<GitHead>> {
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        let stamp = self.stamp_index();
        let kept = read.as_ref().filter(|(at, _)| Some(at) == stamp.as_ref());
        if let Some((_, head)) = kept {
            return Some(head.clone());
        }
        let head = Arc::new(GitHead::read_index(&self.root).ok()?);
        *read = stamp.map(|at| (at, head.clone()));
        Some(head)
    }

    /// Stamps the index file, when there is one.
    fn stamp_index(&self) -> Option<IndexStamp> {
        let file = self.file.get_or_init(|| self.find_index()).as_ref()?;
        let meta = std::fs::metadata(file).ok()?;
        Some((meta.ino(), FileStamp::stamp_metadata(&meta)))
    }

    /// Asks git where its index is, which a linked worktree keeps elsewhere.
    fn find_index(&self) -> Option<PathBuf> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["rev-parse", "--git-path", "index"])
            .output()
            .ok()
            .filter(|output| output.status.success())?;
        let path = String::from_utf8(output.stdout).ok()?;
        Some(self.root.join(path.trim_end_matches('\n')))
    }
}

#[cfg(test)]
mod tracked_index_tests;

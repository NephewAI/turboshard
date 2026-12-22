//! Asks the index whether it tracks a path.

use super::GitHead;
use crate::trace::paths::RepoPath;

impl GitHead {
    /// Whether git tracks a file or a submodule at `path`.
    pub(in crate::trace) fn tracks_file(&self, path: &str) -> bool {
        let path = RepoPath(path.to_owned());
        self.blobs.contains_key(&path) || self.blobless.contains(&path)
    }

    /// Whether git tracks `path` or anything below it.
    pub(in crate::trace) fn holds_tracked(&self, path: &str) -> bool {
        let directory = RepoPath(path.to_owned());
        self.tracks_file(path)
            || self.directories.contains_key(&directory)
            || self.blobless.iter().any(|path| path.is_within(&directory))
    }
}

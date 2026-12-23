//! A link of a `node_modules` directory as it is on disk.

use std::path::{Path, PathBuf};

/// The link at a path, with where it leads.
pub(super) struct DiskLink {
    /// Whether anything is at the path.
    pub(super) is_present: bool,
    /// The absolute path it leads to, or `None` when it leads nowhere.
    target: Option<PathBuf>,
}

impl DiskLink {
    /// Looks at the link at the absolute `path`.
    pub(super) fn read_link(path: &Path) -> Self {
        Self {
            is_present: std::fs::symlink_metadata(path).is_ok(),
            target: std::fs::canonicalize(path).ok(),
        }
    }

    /// Whether it leads through a directory whose name `accepts` takes.
    pub(super) fn leads_through(&self, accepts: impl Fn(&str) -> bool) -> bool {
        self.target
            .iter()
            .flat_map(|target| target.iter())
            .any(|part| part.to_str().is_some_and(&accepts))
    }

    /// Whether it leads to the directory at the absolute `path`.
    pub(super) fn leads_to(&self, path: &Path) -> bool {
        let directory = std::fs::canonicalize(path).ok();
        directory.is_some() && directory == self.target
    }

    /// The directory it leads to, relative to `root`, when it lies below.
    pub(super) fn find_directory(&self, root: &Path) -> Option<&str> {
        self.target.as_ref()?.strip_prefix(root).ok()?.to_str()
    }
}

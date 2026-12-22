//! Tells which listings a task read through, and reads that fact back from a
//! stored trace.

use std::collections::BTreeSet;
use std::path::Path;

use super::access::AccessLog;
use super::format::Trace;
use super::ignored::join_child;
use super::paths::RepoPath;

/// Whether any of `touched` lies below the directory `entry`.
pub(super) fn has_path_below(touched: &[&str], entry: &str) -> bool {
    touched.iter().any(|path| {
        path.strip_prefix(entry)
            .is_some_and(|rest| rest.starts_with('/'))
    })
}

impl AccessLog {
    /// Lists the listed directories that the task read through or whose tracked
    /// files it listed, taking an entry for a subdirectory when it is one under
    /// `root`.
    pub(crate) fn find_whole_listings(&self, root: &Path) -> BTreeSet<String> {
        self.listings
            .keys()
            .filter(|path| {
                self.is_indexed(path)
                    || self.is_listing_whole(path, |entry| {
                        root.join(entry).is_dir()
                    })
            })
            .map(|path| path.0.clone())
            .collect()
    }

    /// Whether the listing of `directory` has a subdirectory, as
    /// `is_subdirectory` says of an entry's path, and the log holds a read,
    /// listing or probe below every subdirectory. Plain files do not count.
    pub(crate) fn is_listing_whole(
        &self,
        directory: &RepoPath,
        is_subdirectory: impl Fn(&str) -> bool,
    ) -> bool {
        let touched: Vec<&str> = self
            .files
            .keys()
            .chain(self.listings.keys())
            .map(|path| path.0.as_str())
            .chain(self.absent.iter().map(String::as_str))
            .collect();
        let subdirectories: Vec<String> = self
            .listings
            .get(directory)
            .into_iter()
            .flatten()
            .map(|name| join_child(&directory.0, name))
            .filter(|entry| is_subdirectory(entry))
            .collect();
        !subdirectories.is_empty()
            && subdirectories
                .iter()
                .all(|entry| has_path_below(&touched, entry))
    }
}

impl Trace {
    /// # Is Listing Whole
    ///
    /// Whether the task had a read, listing or probe below every
    /// subdirectory of the listing of `directory` when it ran, so that a new
    /// entry there is a change.
    #[must_use]
    pub fn is_listing_whole(&self, directory: &str) -> bool {
        self.whole_listings
            .iter()
            .any(|path| self.find_path(*path) == Some(directory))
    }
}

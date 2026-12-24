//! Compares the directories a task listed with what they hold now, leaving out
//! the names git ignores.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::access::AccessLog;
use super::head::GitHead;
use super::ignored::{IgnoredNames, join_child};
use super::paths::RepoPath;
use super::probe::{AccessKind, Probe};

/// The sorted names in a directory, or `None` when it cannot be read.
#[derive(Debug)]
struct DirectoryNames(Option<Vec<String>>);

/// # Listing Check
///
/// The names each directory a task listed holds now, and which names git
/// ignores among those and the ones the task saw.
#[derive(Debug)]
pub(super) struct ListingCheck {
    /// The names that count in each listed directory now.
    current: BTreeMap<RepoPath, DirectoryNames>,
    /// The names git ignores, among the old and the current ones.
    ignored: IgnoredNames,
}

impl ListingCheck {
    /// Reads the directories the log lists and asks git about their names.
    pub(super) fn read_listings(
        root: &Path,
        head: Option<&GitHead>,
        log: &AccessLog,
    ) -> Self {
        let current: BTreeMap<RepoPath, DirectoryNames> = log
            .listings
            .keys()
            .map(|path| {
                let kind = if log.searched.contains(path) {
                    AccessKind::LookUp
                } else {
                    AccessKind::List
                };
                let names = Probe::list_counted(&root.join(path), kind);
                (path.clone(), DirectoryNames(names))
            })
            .collect();
        let now = current
            .iter()
            .filter_map(|(path, names)| Some((path, names.0.as_ref()?)));
        let names = log.listings.iter().chain(now).flat_map(|(path, names)| {
            names.iter().map(|name| join_child(&path.0, name))
        });
        let paths = log
            .files
            .keys()
            .chain(log.listings.keys())
            .map(|path| path.0.clone());
        let candidates =
            names.chain(paths).filter(|path| !path.is_empty()).collect();
        Self {
            current,
            ignored: IgnoredNames::ask_git(root, head, &candidates),
        }
    }

    /// Whether git ignores the repository-relative `path`, which then is
    /// neither an input nor a hazard.
    pub(super) fn is_ignored(&self, path: &str) -> bool {
        self.ignored.is_ignored(path)
    }

    /// Lists the directories of `log` that git ignores, and the listed names
    /// it ignores, which a trace leaves out.
    pub(super) fn list_hidden(&self, log: &AccessLog) -> BTreeSet<String> {
        log.listings
            .iter()
            .flat_map(|(path, names)| {
                let names = names.iter().map(|n| join_child(&path.0, n));
                names.chain(std::iter::once(path.0.clone()))
            })
            .filter(|path| self.ignored.is_ignored(path))
            .collect()
    }

    /// Returns the log without the listings of ignored directories and with
    /// each other listing's ignored names left out.
    pub(super) fn drop_ignored(&self, log: &AccessLog) -> AccessLog {
        let listings = log
            .listings
            .iter()
            .filter(|(path, _)| !self.ignored.is_ignored(&path.0))
            .map(|(path, names)| {
                (path.clone(), self.ignored.keep_unignored(&path.0, names))
            })
            .collect();
        AccessLog {
            listings,
            ..log.clone()
        }
    }

    /// Lists the directories of `log`, which has no ignored names, whose
    /// names differ now.
    pub(super) fn find_changed(&self, log: &AccessLog) -> BTreeSet<String> {
        log.listings
            .iter()
            .filter(|(path, names)| {
                let now = self.current.get(*path).and_then(|n| n.0.as_ref());
                let now =
                    now.map(|now| self.ignored.keep_unignored(&path.0, now));
                now.as_ref() != Some(*names)
            })
            .map(|(path, _)| path.0.clone())
            .collect()
    }
}

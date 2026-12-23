//! What a directory tells a program that only looks up names in it.

use std::collections::BTreeSet;
use std::path::Path;

use super::access::AccessLog;
use super::format::{DirectoryListing, Trace};
use super::head::HeadView;
use super::ignored::join_child;

/// The names of a directory that a lookup in its listing can depend on: all but
/// those of plain directories, which the program opens to look inside. A
/// directory with a dot in its name counts, since it can stand where the
/// program looks for a file.
pub(super) struct SearchedNames(pub(super) BTreeSet<String>);

impl SearchedNames {
    /// Keeps those of `names` that count, where `is_directory` tells the names
    /// of directories.
    fn from_names(
        names: impl IntoIterator<Item = String>,
        is_directory: impl Fn(&str) -> bool,
    ) -> Self {
        let names = names.into_iter();
        let counted =
            names.filter(|name| name.contains('.') || !is_directory(name));
        Self(counted.collect())
    }

    /// Lists the names that count in the `directory` of a commit, or `None`
    /// when the commit has no such directory.
    pub(super) fn list_committed(
        head: &impl HeadView,
        directory: &str,
    ) -> Option<Self> {
        let names = head.list_names(directory)?;
        Some(Self::from_names(names, |name| {
            head.list_names(&join_child(directory, name)).is_some()
        }))
    }
}

/// A directory's path and the names listed there.
type NamedListing<'a> = (&'a str, Vec<&'a str>);

impl Trace {
    /// Lists the directories in which the task only looked up names, each with
    /// the names there that count.
    pub(super) fn searched_directories(
        &self,
    ) -> impl Iterator<Item = NamedListing<'_>> {
        let listings = self.searched.iter();
        listings.filter_map(|listing| listing.resolve_names(self))
    }
}

impl DirectoryListing {
    /// Finds the directory's path and its names in the table of `trace`, or
    /// `None` when the table lacks the path.
    pub(super) fn resolve_names<'a>(
        &self,
        trace: &'a Trace,
    ) -> Option<NamedListing<'a>> {
        let Self(path, names) = self;
        let names = names.iter().filter_map(|name| trace.find_path(*name));
        Some((trace.find_path(*path)?, names.collect()))
    }
}

impl AccessLog {
    /// Returns the log of a task in the repository at `root`, with only the
    /// names that count in each directory where the task just looked up names.
    pub(super) fn keep_searched_names(&self, root: &Path) -> Self {
        let mut log = self.clone();
        log.listings
            .iter_mut()
            .filter(|(path, _)| self.searched.contains(*path))
            .for_each(|(path, names)| {
                let directory = root.join(path);
                let found = std::mem::take(names);
                let kept = SearchedNames::from_names(found, |name| {
                    std::fs::symlink_metadata(directory.join(name))
                        .is_ok_and(|meta| meta.is_dir())
                });
                names.extend(kept.0);
            });
        log
    }
}

//! What a directory tells a program that only looks up names in it.

use std::collections::BTreeSet;
use std::path::Path;

use super::format::{DirectoryListing, Trace};
use super::head::HeadView;
use super::ignored::join_child;

/// The names of a directory that a lookup in its listing can depend on: all but
/// those of plain directories, which the program opens to look inside. A
/// directory with a dot in its name counts, since it can stand where the
/// program looks for a file.
pub(super) struct SearchedNames(pub(super) BTreeSet<String>);

impl SearchedNames {
    /// Whether a lookup can depend on `name`, where `is_directory` tells
    /// whether it names a plain directory.
    fn counts_name(name: &str, is_directory: impl FnOnce() -> bool) -> bool {
        name.contains('.') || !is_directory()
    }

    /// Keeps those of `names` that count, where `is_directory` tells the names
    /// of directories.
    fn from_names(
        names: impl IntoIterator<Item = String>,
        is_directory: impl Fn(&str) -> bool,
    ) -> Self {
        let names = names.into_iter();
        let counted =
            names.filter(|name| Self::counts_name(name, || is_directory(name)));
        Self(counted.collect())
    }

    /// Lists the sorted names that count in a directory on disk, or `None`
    /// when it cannot be read. One read tells the names and which of them are
    /// directories, since another task may remove one a moment later.
    pub(super) fn list_present(directory: &Path) -> Option<Vec<String>> {
        let mut names: Vec<String> = std::fs::read_dir(directory)
            .ok()?
            .map(|entry| {
                let entry = entry?;
                let is_directory = entry.file_type()?.is_dir();
                let name = entry.file_name().to_string_lossy().into_owned();
                Ok(Self::counts_name(&name, || is_directory).then_some(name))
            })
            .collect::<std::io::Result<Vec<_>>>()
            .ok()?
            .into_iter()
            .flatten()
            .collect();
        names.sort();
        Some(names)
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

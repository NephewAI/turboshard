//! What a watched process tree touched, as the recorder sees it call by call.

use std::collections::{BTreeMap, BTreeSet};

use super::ignored::join_child;
use super::paths::{PathClass, RepoPath};
use super::probe::{AccessKind, FileStamp, Probe};
use super::resolution::PackageResolution;

/// Everything one task's process tree touched, first sight kept.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct AccessLog {
    /// The repository files touched, with what they looked like.
    pub(crate) files: BTreeMap<RepoPath, FileStamp>,
    /// The repository directories listed, with their names.
    pub(crate) listings: BTreeMap<RepoPath, Vec<String>>,
    /// The repository paths probed and missing.
    pub(crate) absent: BTreeSet<String>,
    /// The programs run, as repository-relative or absolute paths.
    pub(crate) executables: BTreeSet<String>,
    /// The package versions resolved.
    pub(crate) resolutions: BTreeSet<PackageResolution>,
    /// The existing paths outside the repository.
    pub(crate) outside: BTreeSet<String>,
    /// The repository paths opened for writing.
    pub(crate) written: BTreeSet<String>,
    /// The calls whose path could not be read.
    pub(crate) unreadable: usize,
}

impl AccessLog {
    /// Returns the log with each listing's ignored names left out.
    pub(crate) fn without_ignored(&self, ignored: &BTreeSet<String>) -> Self {
        let listings = self
            .listings
            .iter()
            .map(|(path, names)| {
                (path.clone(), Self::keep_unignored(&path.0, names, ignored))
            })
            .collect();
        Self {
            listings,
            ..self.clone()
        }
    }

    /// Keeps the names of the directory `directory` that git does not
    /// ignore.
    pub(crate) fn keep_unignored(
        directory: &str,
        names: &[String],
        ignored: &BTreeSet<String>,
    ) -> Vec<String> {
        names
            .iter()
            .filter(|name| !ignored.contains(&join_child(directory, name)))
            .cloned()
            .collect()
    }

    /// Whether a probe of `class` for `kind` would add anything, so that the
    /// recorder skips the file system for what it has already seen.
    pub(crate) fn wants_probe(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        match (class, kind) {
            (PathClass::Dropped | PathClass::Resolution(_), _) => false,
            (PathClass::Repository(path), AccessKind::Write) => {
                !self.written.contains(&path.0)
            }
            (PathClass::Repository(path), AccessKind::List) => {
                !self.listings.contains_key(path)
            }
            (
                PathClass::Repository(path),
                AccessKind::Observe | AccessKind::Execute,
            ) => {
                !self.files.contains_key(path) && !self.absent.contains(&path.0)
            }
            (PathClass::Outside(path), _) => !self.outside.contains(path),
        }
    }

    /// Whether a probe of `class` for `kind` has to list the directory it
    /// finds.
    pub(crate) fn wants_listing(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        kind == AccessKind::List && self.wants_probe(class, kind)
    }

    /// Notes that a call's path could not be read.
    pub(crate) fn note_unreadable(&mut self) {
        self.unreadable = self.unreadable.saturating_add(1);
    }

    /// Records one call: the class of its path, how it touches it and what the
    /// file system said at that moment.
    pub(crate) fn record_access(
        &mut self,
        class: PathClass,
        kind: AccessKind,
        probe: Probe,
    ) {
        match class {
            PathClass::Dropped => {}
            PathClass::Resolution(resolution) => {
                self.resolutions.insert(resolution);
            }
            PathClass::Outside(path) => self.record_outside(path, kind, &probe),
            PathClass::Repository(path) => {
                self.record_repository(path, kind, probe);
            }
        }
    }

    /// Records a touch of a path outside the repository, which counts only when
    /// it exists.
    fn record_outside(
        &mut self,
        path: String,
        kind: AccessKind,
        probe: &Probe,
    ) {
        let exists = matches!(probe, Probe::File(_) | Probe::Directory(_));
        if exists && kind == AccessKind::Execute {
            self.executables.insert(path.clone());
        }
        if exists && kind != AccessKind::Write {
            self.outside.insert(path);
        }
    }

    /// Records a touch of a repository path.
    fn record_repository(
        &mut self,
        path: RepoPath,
        kind: AccessKind,
        probe: Probe,
    ) {
        match kind {
            AccessKind::Write => {
                self.written.insert(path.0);
            }
            AccessKind::Execute | AccessKind::Observe | AccessKind::List => {
                self.record_probe(path, kind, probe);
            }
        }
    }

    /// Records what the file system said about a repository path.
    fn record_probe(&mut self, path: RepoPath, kind: AccessKind, probe: Probe) {
        match probe {
            Probe::Absent => {
                self.absent.insert(path.0);
            }
            Probe::File(stamp) => {
                if kind == AccessKind::Execute {
                    self.executables.insert(path.0.clone());
                }
                self.files.entry(path).or_insert(stamp);
            }
            Probe::Directory(Some(names)) if kind == AccessKind::List => {
                self.listings.entry(path).or_insert(names);
            }
            Probe::Directory(_) | Probe::Unknown => {}
        }
    }
}

#[cfg(test)]
mod access_tests;

//! What a watched process tree touched, as the recorder sees it call by call.

use std::collections::{BTreeMap, BTreeSet};

use super::lookup::LinkLookup;
use super::outside::OutsideAccess;
use super::paths::{PathClass, RepoPath};
use super::probe::{AccessKind, FileStamp, Probe};
use super::resolution::PackageResolution;
use super::runner_manifest::RunnerRead;

/// Everything one task's process tree touched, first sight kept.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct AccessLog {
    /// The repository files touched, with what they looked like.
    pub(crate) files: BTreeMap<RepoPath, FileStamp>,
    /// The repository directories listed, with their names.
    pub(crate) listings: BTreeMap<RepoPath, Vec<String>>,
    /// The directories among those of `listings` in which the task only looked
    /// up names.
    pub(crate) searched: BTreeSet<RepoPath>,
    /// The repository directories below which tracked files were listed.
    pub(crate) indexed: BTreeSet<RepoPath>,
    /// The repository paths probed and missing.
    pub(crate) absent: BTreeSet<String>,
    /// The programs of the repository that ran.
    pub(crate) executables: BTreeSet<String>,
    /// The package versions resolved.
    pub(crate) resolutions: BTreeSet<PackageResolution>,
    /// The links looked through, with whether their directory was listed.
    pub(crate) links: BTreeMap<LinkLookup, bool>,
    /// What was touched outside the repository.
    pub(crate) outside: OutsideAccess,
    /// The root manifest as the program that runs the script read it, or `None`
    /// when that program did not.
    pub(crate) runner: Option<RunnerRead>,
    /// The repository paths opened for writing.
    pub(crate) written: BTreeSet<String>,
    /// The calls and programs the recorder could not see, so that the log may
    /// miss an input.
    pub(crate) unseen: usize,
    /// When the task started, or `None` when the recorder did not note it.
    pub(crate) started: Option<std::time::SystemTime>,
}

impl AccessLog {
    /// Notes `count` calls or programs that the recorder could not see.
    pub(crate) fn note_unseen(&mut self, count: usize) {
        self.unseen = self.unseen.saturating_add(count);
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
            PathClass::Link(lookup) => self.record_link(lookup, kind),
            PathClass::Resolution(resolution) => {
                self.resolutions.insert(resolution);
            }
            PathClass::Outside(path) => {
                self.outside.record_touch(path, kind, &probe);
            }
            PathClass::Repository(path) => {
                self.record_repository(path, kind, probe);
            }
        }
    }

    /// Records a look through a link; a write there is a tool's own.
    fn record_link(&mut self, lookup: LinkLookup, kind: AccessKind) {
        if kind != AccessKind::Write {
            *self.links.entry(lookup).or_default() |= kind == AccessKind::List;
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
            AccessKind::ListTracked => {
                self.indexed.insert(path);
            }
            AccessKind::Execute
            | AccessKind::Observe
            | AccessKind::List
            | AccessKind::LookUp => {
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
            Probe::Directory(Some(names)) if kind.is_listing() => {
                self.record_listing(path, kind, names);
            }
            Probe::Directory(_) | Probe::Unknown => {}
        }
    }

    /// Records the names of a directory. The names that count for a lookup give
    /// way to all of them once the task lists the directory as a whole.
    fn record_listing(
        &mut self,
        path: RepoPath,
        kind: AccessKind,
        names: Vec<String>,
    ) {
        if kind == AccessKind::List {
            if self.searched.remove(&path) {
                self.listings.remove(&path);
            }
        } else if !self.listings.contains_key(&path) {
            self.searched.insert(path.clone());
        }
        self.listings.entry(path).or_insert(names);
    }
}

#[cfg(test)]
mod access_tests;

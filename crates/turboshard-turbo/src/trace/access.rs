//! What a watched process tree touched, as the recorder sees it call by call.

use std::collections::{BTreeMap, BTreeSet};

use super::outside::OutsideAccess;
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
    /// The repository directories below which tracked files were listed.
    pub(crate) indexed: BTreeSet<RepoPath>,
    /// The repository paths probed and missing.
    pub(crate) absent: BTreeSet<String>,
    /// The programs of the repository that ran.
    pub(crate) executables: BTreeSet<String>,
    /// The package versions resolved.
    pub(crate) resolutions: BTreeSet<PackageResolution>,
    /// What was touched outside the repository.
    pub(crate) outside: OutsideAccess,
    /// The repository paths opened for writing.
    pub(crate) written: BTreeSet<String>,
    /// The calls and programs the recorder could not see, so that the log may
    /// miss an input.
    pub(crate) unseen: usize,
    /// When the task started, or `None` when the recorder did not note it.
    pub(crate) started: Option<std::time::SystemTime>,
}

impl AccessLog {
    /// Whether a probe of `class` for `kind` would add anything, so that the
    /// recorder skips the file system for what it has already seen.
    pub(crate) fn wants_probe(
        &self,
        class: &PathClass,
        kind: AccessKind,
    ) -> bool {
        match (class, kind) {
            (
                PathClass::Dropped
                | PathClass::SharedStore
                | PathClass::Resolution(_),
                _,
            ) => false,
            (PathClass::Repository(path), AccessKind::Write) => {
                !self.written.contains(&path.0)
            }
            (PathClass::Repository(path), AccessKind::List) => {
                !self.listings.contains_key(path)
            }
            (PathClass::Repository(path), AccessKind::ListTracked) => {
                !self.indexed.contains(path)
            }
            (PathClass::Repository(path), AccessKind::Observe) => {
                !self.files.contains_key(path) && !self.absent.contains(&path.0)
            }
            (PathClass::Repository(path), AccessKind::Execute) => {
                !self.executables.contains(&path.0)
                    && !self.absent.contains(&path.0)
            }
            (PathClass::Outside(path), _) => {
                self.outside.wants_touch(path, kind)
            }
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
            PathClass::SharedStore => self.unseen = self.unseen.max(1),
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

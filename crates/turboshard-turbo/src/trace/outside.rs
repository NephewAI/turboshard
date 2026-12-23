//! What a task touched outside the repository.

use std::collections::BTreeSet;

use super::probe::{AccessKind, Probe};

/// The paths outside the repository that a task touched, as absolute paths.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct OutsideAccess {
    /// The files read and the directories listed.
    pub(super) read: BTreeSet<String>,
    /// The paths opened for writing.
    pub(super) written: BTreeSet<String>,
}

impl OutsideAccess {
    /// Whether a touch of `path` for `kind` could add anything.
    pub(super) fn wants_touch(&self, path: &str, kind: AccessKind) -> bool {
        match kind {
            AccessKind::Write => !self.written.contains(path),
            AccessKind::ListTracked => false,
            AccessKind::Observe
            | AccessKind::List
            | AccessKind::LookUp
            | AccessKind::Execute => !self.read.contains(path),
        }
    }

    /// Records a write, a read file or a listed directory. That a directory
    /// exists says nothing about what the task read.
    pub(super) fn record_touch(
        &mut self,
        path: String,
        kind: AccessKind,
        probe: &Probe,
    ) {
        match (probe, kind) {
            (_, AccessKind::Write) => {
                self.written.insert(path);
            }
            (Probe::Directory(_), kind) if !kind.is_listing() => {}
            (Probe::File(_) | Probe::Directory(_), _) => {
                self.read.insert(path);
            }
            (Probe::Absent | Probe::Unknown, _) => {}
        }
    }

    /// Returns the accesses with only the reads of the paths `keeps` accepts.
    pub(super) fn keep_reads(&self, keeps: impl Fn(&str) -> bool) -> Self {
        Self {
            read: self
                .read
                .iter()
                .filter(|path| keeps(path))
                .cloned()
                .collect(),
            written: self.written.clone(),
        }
    }

    /// Lists what the task read there and did not write itself.
    pub(super) fn list_inputs(&self) -> impl Iterator<Item = &str> {
        self.read.difference(&self.written).map(String::as_str)
    }
}

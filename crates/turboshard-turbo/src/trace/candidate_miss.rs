//! Why one stored trace does not hold, and which paths would explain it.

use std::collections::BTreeSet;

use super::miss::{MissKind, TraceMiss};

/// One thing that a task read and the commit has otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ReadDifference {
    /// The difference as the report words it.
    miss: TraceMiss,
    /// The paths that changed: a file, or each name a directory gained or
    /// lost. `None` when a read file is not in the commit, since git may never
    /// have tracked it.
    paths: Option<Vec<String>>,
}

impl ReadDifference {
    /// A difference of `kind` at the one path `path`.
    pub(super) fn at_path(kind: MissKind, path: &str) -> Self {
        Self::among_paths(kind, path, vec![path.to_owned()])
    }

    /// A difference of `kind` that is reported at `path` and lies in `paths`.
    pub(super) fn among_paths(
        kind: MissKind,
        path: &str,
        paths: Vec<String>,
    ) -> Self {
        Self {
            miss: TraceMiss::about(kind, path),
            paths: Some(paths),
        }
    }

    /// A read file at `path` that the commit does not hold.
    pub(super) fn of_untracked(path: &str) -> Self {
        Self {
            miss: TraceMiss::about(MissKind::UntrackedRead, path),
            paths: None,
        }
    }
}

/// # Candidate Miss
///
/// Why one stored trace does not hold at the commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CandidateMiss {
    /// The first difference found.
    pub(super) miss: TraceMiss,
    /// Every path the task read that the commit has otherwise, never empty.
    /// `None` when something else keeps the trace from holding too, such as a
    /// package the task loaded.
    pub(super) changed: Option<BTreeSet<String>>,
}

impl From<TraceMiss> for CandidateMiss {
    fn from(miss: TraceMiss) -> Self {
        Self {
            miss,
            changed: None,
        }
    }
}

impl CandidateMiss {
    /// Gathers every one of `differences`, or `None` when there is none.
    pub(super) fn gather_differences(
        mut differences: impl Iterator<Item = ReadDifference>,
    ) -> Option<Self> {
        let first = differences.next()?;
        let miss = first.miss.clone();
        let paths = std::iter::once(first).chain(differences);
        let paths: Option<Vec<Vec<String>>> =
            paths.map(|difference| difference.paths).collect();
        Some(Self {
            miss,
            changed: paths.map(|all| all.into_iter().flatten().collect()),
        })
    }

    /// Keeps the changed paths only when the rest of the trace passes `check`.
    pub(super) fn with_check(
        self,
        check: impl FnOnce() -> Result<(), TraceMiss>,
    ) -> Self {
        Self {
            changed: self.changed.filter(|_| check().is_ok()),
            ..self
        }
    }
}

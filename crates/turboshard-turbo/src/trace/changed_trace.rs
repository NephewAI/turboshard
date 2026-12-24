//! The trace of a missed task that only changed files keep from holding.

use std::collections::BTreeSet;

use super::stored::StoredTrace;

/// # Changed Trace
///
/// A stored trace of a missed task from which the commit differs only in paths
/// the task read. The packages the task loaded and the rest of what it did are
/// as the commit has them, so whoever knows that the changed paths cannot
/// affect the task knows that the trace holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedTrace {
    /// The trace as stored.
    pub trace: StoredTrace,
    /// Every path the task read that the commit has otherwise, relative to the
    /// repository root and never empty: an edited file, a path that now
    /// exists, or a name that a listed directory gained or lost.
    pub changed: BTreeSet<String>,
}

impl ChangedTrace {
    /// Gives the one of two with fewer changed paths, or `earlier` when they
    /// have as many.
    pub(super) fn pick_closest(earlier: Self, later: Self) -> Self {
        if later.changed.len() < earlier.changed.len() {
            later
        } else {
            earlier
        }
    }
}

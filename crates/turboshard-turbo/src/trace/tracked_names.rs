//! Finds which of some paths git tracks, so that the ignore rules are not
//! asked about them.

use std::collections::BTreeSet;

use super::head::GitHead;

/// # Tracked Names
///
/// The paths, among those asked about, that git tracks as a file or as a
/// directory that holds a tracked file, since every checkout has them. When git
/// cannot answer, none is tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct TrackedNames(BTreeSet<String>);

impl TrackedNames {
    /// Lists which of `candidates` the index `head` tracks; `None` tracks
    /// nothing.
    pub(super) fn list_tracked(
        head: Option<&GitHead>,
        candidates: &BTreeSet<String>,
    ) -> Self {
        let tracked = candidates
            .iter()
            .filter(|path| head.is_some_and(|head| head.holds_tracked(path)));
        Self(tracked.cloned().collect())
    }

    /// Names each candidate that is not tracked, as a file and as a directory,
    /// the two ways git's ignore patterns can match it.
    pub(super) fn pick_questions(
        &self,
        candidates: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        candidates
            .iter()
            .filter(|path| !self.0.contains(*path))
            .flat_map(|path| [path.clone(), format!("{path}/")])
            .collect()
    }
}

#[cfg(test)]
mod tracked_names_tests;

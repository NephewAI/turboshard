//! Decides whether a recorded trace still holds at the current commit.

use std::collections::BTreeSet;

use super::candidate_miss::{CandidateMiss, ReadDifference};
use super::format::Trace;
use super::head::HeadView;
use super::ignored::{GIT_DIRECTORY, join_child};
use super::miss::MissKind;
use super::reads::ReadCheck;
use super::searched_names::SearchedNames;

/// # Trace Matcher
///
/// Checks recorded traces against the files the current commit holds.
#[derive(Debug, Clone, Copy)]
pub(super) struct TraceMatcher<'a, Head: HeadView> {
    /// The commit's files.
    head: &'a Head,
}

impl<'a, Head: HeadView> TraceMatcher<'a, Head> {
    /// Matches traces against `head`.
    pub(super) const fn new(head: &'a Head) -> Self {
        Self { head }
    }

    /// # Check Trace
    ///
    /// Passes when everything the task read is as the commit has it: every
    /// tracked file has the same blob id, every listed directory the same
    /// names, every searched one the same names that count and every missing
    /// path is still missing. A trace that read an untracked file never passes.
    /// The packages the task loaded are checked through the recorded links,
    /// which lead to all of them. A failure names every path that changed.
    pub(super) fn check_trace(
        &self,
        trace: &'a Trace,
    ) -> Result<(), CandidateMiss> {
        let differences = ReadCheck { head: self.head }
            .list_changed(trace)
            .chain(self.list_other_listings(trace))
            .chain(self.list_appeared(trace));
        CandidateMiss::gather_differences(differences).map_or(Ok(()), Err)
    }

    /// Lists the directories whose names differ.
    fn list_other_listings(
        &self,
        trace: &'a Trace,
    ) -> impl Iterator<Item = ReadDifference> + 'a {
        let head = self.head;
        let listed = trace
            .listed_directories()
            .map(|(at, names)| (at, names, head.list_names(at)));
        let searched = trace.searched_directories().map(|(at, names)| {
            let now = SearchedNames::list_committed(head, at);
            (at, names, now.map(|now| now.0))
        });
        listed.chain(searched).filter_map(|(at, names, now)| {
            Self::compare_names(at, &names, now.as_ref())
        })
    }

    /// Compares the names a task saw in `directory` with those the commit has
    /// there, `None` when it has no such directory.
    fn compare_names(
        directory: &str,
        recorded: &[&str],
        now: Option<&BTreeSet<String>>,
    ) -> Option<ReadDifference> {
        let kind = MissKind::ListingChanged;
        let recorded: BTreeSet<&str> = recorded
            .iter()
            .copied()
            .filter(|name| *name != GIT_DIRECTORY)
            .collect();
        let Some(now) = now else {
            return Some(ReadDifference::at_path(kind, directory));
        };
        let now = now.iter().map(String::as_str).collect();
        let changed: Vec<String> = recorded
            .symmetric_difference(&now)
            .map(|name| join_child(directory, name))
            .collect();
        (!changed.is_empty())
            .then(|| ReadDifference::among_paths(kind, directory, changed))
    }

    /// Lists the paths the task found missing that the commit has.
    fn list_appeared(
        &self,
        trace: &'a Trace,
    ) -> impl Iterator<Item = ReadDifference> + 'a {
        let head = self.head;
        trace
            .absent_paths()
            .filter(|path| {
                head.find_blob(path).is_some()
                    || head.list_names(path).is_some()
            })
            .map(|path| ReadDifference::at_path(MissKind::PathAppeared, path))
    }
}

#[cfg(test)]
mod matching_tests;

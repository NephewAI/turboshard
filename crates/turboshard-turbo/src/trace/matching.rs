//! Decides whether a recorded trace still holds at the current commit.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::ignored::GIT_DIRECTORY;
use super::miss::{MissKind, TraceMiss};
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
    /// which lead to all of them.
    pub(super) fn check_trace(&self, trace: &Trace) -> Result<(), TraceMiss> {
        ReadCheck { head: self.head }
            .check_reads(trace)
            .and_then(|()| self.check_listings(trace))
            .and_then(|()| self.check_absent(trace))
    }

    /// Fails on a listed directory whose names differ.
    fn check_listings(&self, trace: &Trace) -> Result<(), TraceMiss> {
        let listed = trace
            .listed_directories()
            .map(|(at, names)| (at, names, self.head.list_names(at)));
        let searched = trace.searched_directories().map(|(at, names)| {
            let now = SearchedNames::list_committed(self.head, at);
            (at, names, now.map(|now| now.0))
        });
        listed
            .chain(searched)
            .try_for_each(|(directory, names, now)| {
                let recorded: BTreeSet<String> = names
                    .iter()
                    .filter(|name| **name != GIT_DIRECTORY)
                    .map(|name| (*name).to_owned())
                    .collect();
                (now == Some(recorded)).then_some(()).ok_or_else(|| {
                    TraceMiss::about(MissKind::ListingChanged, directory)
                })
            })
    }

    /// Fails on a path the task found missing that the commit has.
    fn check_absent(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.absent_paths().try_for_each(|path| {
            let present = self.head.find_blob(path).is_some()
                || self.head.list_names(path).is_some();
            (!present)
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::PathAppeared, path))
        })
    }
}

#[cfg(test)]
mod matching_tests;

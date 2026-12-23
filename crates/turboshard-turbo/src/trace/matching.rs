//! Decides whether a recorded trace still holds at the current commit.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::ignored::GIT_DIRECTORY;
use super::installed::InstalledSets;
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
    /// names, every searched one the same names that count, every missing path
    /// is still missing and every package the task loaded is one of
    /// `installed`, what the lockfile installs for the task's package and the
    /// workspace packages it depends on, or one that a recorded link leads to.
    /// `None` means that nobody could work the installs out. A trace that read
    /// an untracked file never passes.
    pub(super) fn check_trace(
        &self,
        trace: &Trace,
        installed: Option<&InstalledSets>,
    ) -> Result<(), TraceMiss> {
        ReadCheck { head: self.head }
            .check_reads(trace)
            .and_then(|()| self.check_listings(trace))
            .and_then(|()| self.check_absent(trace))
            .and_then(|()| Self::check_installed(trace, installed))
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

    /// Fails on a loaded package version that neither the lockfile installs
    /// for the task's package nor a link that the task followed leads to. The
    /// links' answers are compared with the commit's on their own.
    fn check_installed(
        trace: &Trace,
        installed: Option<&InstalledSets>,
    ) -> Result<(), TraceMiss> {
        trace.resolutions.iter().try_for_each(|loaded| {
            let is_installed = installed
                .is_some_and(|installed| installed.holds_resolution(loaded));
            (is_installed
                || trace.links.iter().any(|link| link.leads_to(loaded)))
            .then_some(())
            .ok_or_else(|| {
                TraceMiss::about(
                    MissKind::Lockfile,
                    &format!("{}@{}", loaded.name, loaded.version.0),
                )
            })
        })
    }
}

#[cfg(test)]
mod matching_tests;

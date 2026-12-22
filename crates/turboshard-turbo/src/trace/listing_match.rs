//! Checks the directories a trace listed against the commit's names.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::ignored::GIT_DIRECTORY;
use super::miss::{MissKind, TraceMiss};

/// # Listing Match
///
/// Checks listings against a head view.
pub(super) struct ListingMatch<'a, Head: HeadView> {
    /// The commit's files.
    pub(super) head: &'a Head,
}

impl<Head: HeadView> ListingMatch<'_, Head> {
    /// Fails on a listed directory whose names differ.
    pub(super) fn check_listings(
        &self,
        trace: &Trace,
    ) -> Result<(), TraceMiss> {
        trace
            .listed_directories()
            .try_for_each(|(directory, names)| {
                self.is_unchanged(directory, &names)
                    .then_some(())
                    .ok_or_else(|| {
                        TraceMiss::about(MissKind::ListingChanged, directory)
                    })
            })
    }

    /// Whether the commit's names of `directory` are the recorded ones.
    fn is_unchanged(&self, directory: &str, names: &[&str]) -> bool {
        let recorded: BTreeSet<String> = names
            .iter()
            .filter(|name| **name != GIT_DIRECTORY)
            .map(|name| (*name).to_owned())
            .collect();
        self.head.list_names(directory) == Some(recorded)
    }
}

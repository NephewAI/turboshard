//! Checks the directories a trace listed against the commit's names.

use std::collections::BTreeSet;

use super::format::Trace;
use super::head::HeadView;
use super::ignored::{GIT_DIRECTORY, join_child};
use super::matching::MatchContext;
use super::miss::{MissKind, TraceMiss};
use super::whole_listing::has_path_below;

/// # Listing Match
///
/// Checks listings against a head view.
pub(super) struct ListingMatch<'a, Head: HeadView> {
    /// The commit's files.
    pub(super) head: &'a Head,
}

/// Whether `directory` is the package directory `package` or lies inside it,
/// where the repository root as package holds every directory.
fn is_inside_package(package: &str, directory: &str) -> bool {
    package.is_empty()
        || directory == package
        || directory
            .strip_prefix(package)
            .is_some_and(|rest| rest.starts_with('/'))
}

impl<Head: HeadView> ListingMatch<'_, Head> {
    /// Fails on a listed directory whose names differ. Above the task's own
    /// package, an entry that came or went does not count when the trace read
    /// nothing below it and the listing was not read through.
    pub(super) fn check_listings(
        &self,
        trace: &Trace,
        context: &MatchContext<'_>,
    ) -> Result<(), TraceMiss> {
        let package = context
            .own_manifest
            .rsplit_once('/')
            .map_or("", |(directory, _)| directory);
        let touched: Vec<&str> = trace
            .read_files()
            .map(|(path, _)| path)
            .chain(trace.listed_directories().map(|(path, _)| path))
            .chain(trace.absent_paths())
            .collect();
        trace
            .listed_directories()
            .try_for_each(|(directory, names)| {
                let above = !is_inside_package(package, directory)
                    && !trace.is_listing_whole(directory);
                self.is_unchanged(
                    directory,
                    &names,
                    above.then_some(touched.as_slice()),
                )
                .then_some(())
                .ok_or_else(|| {
                    TraceMiss::about(MissKind::ListingChanged, directory)
                })
            })
    }

    /// Whether the commit's names of `directory` are the recorded ones, apart
    /// from entries nothing in `touched` lies below; `None` compares in full.
    fn is_unchanged(
        &self,
        directory: &str,
        names: &[&str],
        touched: Option<&[&str]>,
    ) -> bool {
        let recorded: BTreeSet<String> = names
            .iter()
            .filter(|name| **name != GIT_DIRECTORY)
            .map(|name| (*name).to_owned())
            .collect();
        self.head.list_names(directory).is_some_and(|now| {
            now.symmetric_difference(&recorded).all(|entry| {
                touched.is_some_and(|touched| {
                    !has_path_below(touched, &join_child(directory, entry))
                })
            })
        })
    }
}

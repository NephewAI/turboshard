//! The directories that a bundler lists to look up names in them.

use std::collections::BTreeSet;

use super::lookup::{LinkLookup, LookupBase};
use super::paths::{PathClass, PathClassifier};
use super::shim_log::{ShimKind, ShimLine};

/// The lines of one task's log, for telling what a bundler's listing means.
///
/// esbuild lists each directory above a file that it resolves, and then looks
/// up single names in the listing. It opens every directory it looks for, so
/// the log has those names, found or not. What only the listing tells it is
/// which files there are, and in pnpm's store the directories that hold
/// packages have no files that a commit decides.
pub(super) struct BundlerListings<'a> {
    /// Sorts the paths the task touched.
    pub(super) classifier: &'a PathClassifier,
    /// Every line of the log.
    pub(super) lines: &'a BTreeSet<ShimLine>,
}

impl BundlerListings<'_> {
    /// Whether the line is a bundler's listing of pnpm's store, or of what it
    /// hoists there, that says nothing more than the log's other lines. An
    /// import by pattern enters every directory that it finds instead, and
    /// then the listing counts.
    pub(super) fn is_passing_look(&self, line: &ShimLine) -> bool {
        line.kind == ShimKind::BundlerList
            && matches!(
                self.classifier.classify_path(&line.path),
                PathClass::Link(LinkLookup {
                    base: LookupBase::Hoisted,
                    ..
                })
            )
            && !self.enters_every_directory(&line.path)
    }

    /// Whether the bundler listed each directory in `parent`, and there is one.
    /// It follows no links when it looks for files by pattern.
    fn enters_every_directory(&self, parent: &str) -> bool {
        let mut directories = std::fs::read_dir(parent)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| ShimLine {
                kind: ShimKind::BundlerList,
                path: entry.path().to_string_lossy().into_owned(),
            })
            .peekable();
        directories.peek().is_some()
            && directories.all(|listing| self.lines.contains(&listing))
    }
}

#[cfg(test)]
mod bundler_listing_tests;

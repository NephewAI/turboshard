//! The directories that a bundler lists to look up names in them.

use std::collections::BTreeSet;
use std::fs::DirEntry;
use std::time::SystemTime;

use super::birth_time::read_birth_time;
use super::paths::{PathClass, PathClassifier};
use super::probe::AccessKind;
use super::shim_log::{ShimKind, ShimLine};

/// The lines of one task's log, for telling what a bundler's listing means.
///
/// esbuild lists each directory above a file that it resolves, and then looks
/// up single names in the listing. It opens every directory that it looks for,
/// so the log has the names of those, found or not. An import by pattern reads
/// the whole listing instead, and enters every directory in it but no link.
pub(super) struct BundlerListings<'a> {
    /// Sorts the paths the task touched.
    pub(super) classifier: &'a PathClassifier,
    /// Every line of the log.
    pub(super) lines: &'a BTreeSet<ShimLine>,
    /// When the task started.
    pub(super) started: SystemTime,
}

impl BundlerListings<'_> {
    /// Tells how the program touched the line's path, or gives `None` for a
    /// line that touches none. A bundler's listing counts like any other
    /// unless the log shows that no pattern was looked for in it.
    pub(super) fn find_access(&self, line: &ShimLine) -> Option<AccessKind> {
        let kind = line.kind.to_access()?;
        let is_whole =
            kind == AccessKind::LookUp && !self.has_passed(&line.path);
        Some(if is_whole { AccessKind::List } else { kind })
    }

    /// Whether the bundler left a directory in `parent` unopened, or `parent`
    /// holds nothing but the links of installed packages. A directory that may
    /// be younger than the task shows nothing, since it can have come after
    /// the bundler looked.
    fn has_passed(&self, parent: &str) -> bool {
        let mut directories = std::fs::read_dir(parent)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| self.is_old_directory(entry))
            .map(|entry| ShimLine {
                kind: ShimKind::BundlerList,
                path: entry.path().to_string_lossy().into_owned(),
            })
            .peekable();
        let class = self.classifier.classify_path(parent);
        let holds_links = matches!(class, PathClass::Link(_));
        (holds_links && directories.peek().is_none())
            || directories.any(|listing| !self.lines.contains(&listing))
    }

    /// Whether the entry is a directory that was there when the task started.
    fn is_old_directory(&self, entry: &DirEntry) -> bool {
        entry.file_type().is_ok_and(|kind| kind.is_dir())
            && read_birth_time(&entry.path())
                .is_some_and(|born| born < self.started)
    }
}

#[cfg(test)]
mod bundler_listing_tests;

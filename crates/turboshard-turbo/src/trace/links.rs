//! Where a path leads through its symbolic links.

use std::path::{Component, Path, PathBuf};

/// The most links followed one into the next, as the kernel allows.
const MOST_HOPS: usize = 40;
/// The directory whose links lead to the looking process's own files.
const PROCESS_DIRECTORY: &str = "/proc";

/// # Linked Path
///
/// An absolute path as a call named it, which may run through symbolic links.
pub(super) struct LinkedPath<'a>(pub(super) &'a Path);

impl LinkedPath<'_> {
    /// Lists where the path leads after each link in it, for as much of it as
    /// exists. The last is where it ends, and a path through no link has none.
    pub(super) fn list_hops(&self) -> Vec<PathBuf> {
        let first = (!self.0.starts_with(PROCESS_DIRECTORY))
            .then(|| follow_first_link(self.0))
            .flatten();
        std::iter::successors(first, |path| follow_first_link(path))
            .take(MOST_HOPS)
            .collect()
    }
}

/// Replaces the first link in the absolute `path` with what it leads to, or
/// returns `None` when no part of the path is a link.
fn follow_first_link(path: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    let mut walked = PathBuf::new();
    let target = parts.by_ref().find_map(|part| {
        if part == Component::ParentDir {
            walked.pop();
        } else {
            walked.push(part);
        }
        std::fs::read_link(&walked).ok()
    })?;
    walked.pop();
    walked.push(target);
    walked.extend(parts);
    Some(walked)
}

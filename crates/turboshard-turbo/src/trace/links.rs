//! Where a path leads through its symbolic links.

use std::path::{Path, PathBuf};

/// The most links followed one into the next, as the kernel allows.
const MOST_HOPS: u8 = 40;
/// The directory whose links lead to the looking process's own files.
const PROCESS_DIRECTORY: &str = "/proc";

/// # Linked Path
///
/// A path as a call named it, which may run through symbolic links.
pub(super) struct LinkedPath<'a>(pub(super) &'a Path);

impl LinkedPath<'_> {
    /// Follows every link in the path, for as much of it as exists, and
    /// returns where it leads when that is somewhere else.
    pub(super) fn find_target(&self) -> Option<PathBuf> {
        (!self.0.starts_with(PROCESS_DIRECTORY))
            .then(|| follow_links(self.0, MOST_HOPS))
            .filter(|target| target.as_os_str() != self.0.as_os_str())
    }
}

/// Resolves `path` as far as it exists, and keeps the names below that.
fn follow_links(path: &Path, hops: u8) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| {
        let parent = path.parent();
        let linked = std::fs::read_link(path).ok().zip(parent);
        match (linked, hops.checked_sub(1)) {
            (Some((target, parent)), Some(left)) => {
                follow_links(&parent.join(target), left)
            }
            _ => parent.zip(path.file_name()).map_or_else(
                || path.to_owned(),
                |(parent, name)| follow_links(parent, hops).join(name),
            ),
        }
    })
}

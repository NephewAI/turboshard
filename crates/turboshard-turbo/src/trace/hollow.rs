//! Finds the directories that hold nothing a checkout has.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::head::GitHead;

/// # Hollow Directories
///
/// The repository at `root`, asked which directories hold no tracked file and
/// no untracked file that git does not ignore.
pub(super) struct HollowDirectories<'a> {
    /// The repository root.
    pub(super) root: &'a Path,
    /// The index, or `None` when git cannot read it.
    pub(super) head: Option<&'a GitHead>,
}

impl HollowDirectories<'_> {
    /// Lists the candidates, apart from the `known` ones, that are hollow
    /// directories. When git cannot say, there are none.
    pub(super) fn find_hollow(
        &self,
        candidates: &BTreeSet<String>,
        known: &BTreeSet<String>,
    ) -> Vec<String> {
        let Some(head) = self.head else {
            return Vec::new();
        };
        let directories: Vec<&String> = candidates
            .iter()
            .filter(|path| !known.contains(*path))
            .filter(|path| !head.holds_tracked(path))
            .filter(|path| self.is_directory(path))
            .collect();
        (!directories.is_empty())
            .then(|| self.list_held_directories(&directories))
            .flatten()
            .map(|held| {
                directories
                    .into_iter()
                    .filter(|path| !held.contains(*path))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Whether the path is a directory, which a link to one is not.
    fn is_directory(&self, path: &str) -> bool {
        std::fs::symlink_metadata(self.root.join(path))
            .is_ok_and(|meta| meta.is_dir())
    }

    /// Lists every directory at or above a file below `directories` that git
    /// shows as untracked, walking those directories alone.
    fn list_held_directories(
        &self,
        directories: &[&String],
    ) -> Option<BTreeSet<String>> {
        let output = Command::new("git")
            .arg("-C")
            .arg(self.root)
            .args(["--literal-pathspecs", "ls-files", "-z", "--others"])
            .args(["--exclude-standard", "--"])
            .args(directories)
            .output()
            .ok()
            .filter(|output| output.status.success())?;
        Some(
            output
                .stdout
                .split(|byte| *byte == 0)
                .map(|path| String::from_utf8_lossy(path).into_owned())
                .flat_map(|path| {
                    path.match_indices('/')
                        .filter_map(|(at, _)| path.get(..at).map(str::to_owned))
                        .collect::<Vec<_>>()
                })
                .collect(),
        )
    }
}

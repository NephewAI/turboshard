//! Asks git which of some paths it tracks, so that the ignore rules are not
//! asked about them.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// # Tracked Names
///
/// The paths, among those asked about, that git tracks as a file or as a
/// directory that holds a tracked file, since every checkout has them. When git
/// cannot answer, none is tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct TrackedNames(BTreeSet<String>);

impl TrackedNames {
    /// Lists which of `candidates` git tracks in the repository at `root`.
    pub(super) fn list_tracked(
        root: &Path,
        candidates: &BTreeSet<String>,
    ) -> Self {
        let tracked = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["ls-files", "-z"])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| output.stdout)
            .unwrap_or_default();
        Self(
            tracked
                .split(|byte| *byte == 0)
                .map(|name| String::from_utf8_lossy(name).into_owned())
                .flat_map(|name| {
                    std::iter::successors(Some(name), |path| {
                        path.rsplit_once('/')
                            .map(|(parent, _)| parent.to_owned())
                    })
                    .filter(|path| candidates.contains(path))
                    .collect::<Vec<_>>()
                })
                .collect(),
        )
    }

    /// Names each candidate that is not tracked, as a file and as a directory,
    /// the two ways git's ignore patterns can match it.
    pub(super) fn pick_questions(
        &self,
        candidates: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        candidates
            .iter()
            .filter(|path| !self.0.contains(*path))
            .flat_map(|path| [path.clone(), format!("{path}/")])
            .collect()
    }
}

#[cfg(test)]
mod tracked_names_tests;

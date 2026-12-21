//! Asks git which paths its ignore rules leave out, so that a directory's
//! listing counts only the names a checkout would have.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use super::hollow::HollowDirectories;

/// The name of git's own directory, which a checkout lists but git never
/// tracks or reports as ignored.
pub(super) const GIT_DIRECTORY: &str = ".git";

/// Joins the directory `directory` and a name below it, where the repository
/// root is the empty string.
pub(super) fn join_child(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// # Ignored Names
///
/// The repository-relative paths, among those asked about, that git ignores. A
/// path git tracks is never ignored. When git cannot answer, none is ignored,
/// which makes a listing stricter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct IgnoredNames(BTreeSet<String>);

impl IgnoredNames {
    /// Asks git, in the repository at `root`, which of `candidates` it
    /// ignores, leaving out the files and directories it tracks. A candidate that is gone
    /// counts as ignored when a directory pattern such as `coverage/` ignores
    /// it, as it was a directory.
    pub(super) fn ask_git(root: &Path, candidates: &BTreeSet<String>) -> Self {
        let asked_for =
            Self::pick_questions(candidates, &list_tracked(root, candidates));
        let asked = (!asked_for.is_empty())
            .then(|| GitCheckIgnore::start(root))
            .flatten();
        let found =
            asked.map(|check| check.ask(&asked_for)).unwrap_or_default();
        let gone: Vec<String> = candidates
            .iter()
            .filter(|path| found.contains(&format!("{path}/")))
            .filter(|path| std::fs::symlink_metadata(root.join(path)).is_err())
            .cloned()
            .collect();
        let known: BTreeSet<String> =
            found.iter().cloned().chain(gone.iter().cloned()).collect();
        let hollow = HollowDirectories { root }.find_hollow(candidates, &known);
        Self(known.into_iter().chain(hollow).collect())
    }

    /// Names each candidate that `tracked` does not hold, as a file and as a
    /// directory, the two ways git's patterns can match it.
    fn pick_questions(
        candidates: &BTreeSet<String>,
        tracked: &BTreeSet<String>,
    ) -> BTreeSet<String> {
        candidates
            .iter()
            .filter(|path| !tracked.contains(*path))
            .flat_map(|path| [path.clone(), format!("{path}/")])
            .collect()
    }

    /// Whether git ignores the repository-relative `path`.
    pub(super) fn is_ignored(&self, path: &str) -> bool {
        self.0.contains(path)
    }

    /// Keeps the names of the directory `directory` that git does not ignore,
    /// leaving out git's own directory.
    pub(super) fn keep_unignored(
        &self,
        directory: &str,
        names: &[String],
    ) -> Vec<String> {
        names
            .iter()
            .filter(|name| {
                *name != GIT_DIRECTORY
                    && !self.is_ignored(&join_child(directory, name))
            })
            .cloned()
            .collect()
    }
}

/// Lists which of `candidates` git tracks as a file or as a directory that holds
/// a tracked file, since every checkout has them; when git cannot say, none.
fn list_tracked(root: &Path, candidates: &BTreeSet<String>) -> BTreeSet<String> {
    let tracked = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| output.stdout)
        .unwrap_or_default();
    tracked
        .split(|byte| *byte == 0)
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .flat_map(|name| {
            std::iter::successors(Some(name), |path| {
                path.rsplit_once('/').map(|(parent, _)| parent.to_owned())
            })
            .filter(|path| candidates.contains(path))
            .collect::<Vec<_>>()
        })
        .collect()
}

/// A running `git check-ignore --stdin`.
struct GitCheckIgnore(Child);

impl GitCheckIgnore {
    /// Starts git in the repository at `root`.
    fn start(root: &Path) -> Option<Self> {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["check-ignore", "-z", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()
            .map(Self)
    }

    /// Sends the candidates, from a thread so that a long answer cannot block
    /// the question, and reads which git ignores. Git exits with 1 when it
    /// ignores none and with more when it fails.
    fn ask(mut self, candidates: &BTreeSet<String>) -> BTreeSet<String> {
        let input: Vec<u8> = candidates
            .iter()
            .flat_map(|path| path.bytes().chain(std::iter::once(0)))
            .collect();
        let stdin = self.0.stdin.take();
        let feeder = std::thread::spawn(move || {
            stdin
                .map(|mut pipe| pipe.write_all(&input))
                .transpose()
                .ok();
        });
        let output = self.0.wait_with_output();
        feeder.join().ok();
        output
            .ok()
            .filter(|output| output.status.code().is_some_and(|c| c <= 1))
            .map(|output| {
                output
                    .stdout
                    .split(|byte| *byte == 0)
                    .filter(|name| !name.is_empty())
                    .map(|name| String::from_utf8_lossy(name).into_owned())
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod ignored_tests;

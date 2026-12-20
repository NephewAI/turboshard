//! Asks git which paths its ignore rules leave out, so that a directory's
//! listing counts only the names a checkout would have.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// Joins the directory `directory` and a name below it, where the repository
/// root is the empty string.
pub(super) fn join_child(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

/// Lists which of `candidates`, as repository-relative paths, git ignores in
/// the repository at `root`. A path git tracks is never ignored. When git
/// cannot answer, none is ignored, which makes a listing stricter.
pub(super) fn find_ignored(
    root: &Path,
    candidates: &BTreeSet<String>,
) -> BTreeSet<String> {
    if candidates.is_empty() {
        return BTreeSet::new();
    }
    GitCheckIgnore::start(root)
        .map(|check| check.ask(candidates))
        .unwrap_or_default()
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
            stdin.map(|mut pipe| pipe.write_all(&input)).transpose().ok();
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

//! Runs git for the tests: committing a workspace and cloning it.

use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use turbopath::AbsoluteSystemPathBuf;

/// Runs `git` with `args` in `dir`.
pub(crate) fn run_git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .expect("git starts");
    assert!(status.success(), "git {} failed", args.join(" "));
}

/// Stages and commits everything in `dir`.
pub(crate) fn commit_all(dir: &Path) {
    run_git(dir, &["add", "-A"]);
    run_git(
        dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "case",
        ],
    );
}

/// A clone of a repository in a temporary directory of its own.
pub(crate) struct GitClone(TempDir);

impl GitClone {
    /// Clones `from` into a new temporary directory.
    pub(crate) fn clone_repository(from: &Path) -> Self {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(&target)
            .status()
            .expect("git starts");
        assert!(status.success(), "git clone failed");
        Self(dir)
    }

    /// Clones `from` into a new temporary directory and checks out only the
    /// paths that the non-cone sparse `patterns` name.
    pub(crate) fn clone_sparse(from: &Path, patterns: &[&str]) -> Self {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .args(["clone", "-q", "--no-checkout"])
            .arg(from)
            .arg(&target)
            .status()
            .expect("git starts");
        assert!(status.success(), "git clone failed");
        let mut args = vec!["sparse-checkout", "set", "--no-cone"];
        args.extend(patterns);
        run_git(&target, &args);
        run_git(&target, &["checkout", "-q"]);
        Self(dir)
    }

    /// Returns the directory that the repository was cloned into.
    pub(crate) fn root_path(&self) -> PathBuf {
        self.0.path().join("clone")
    }

    /// Returns the clone's root as an absolute path that turbo takes.
    pub(crate) fn turbo_root(&self) -> AbsoluteSystemPathBuf {
        AbsoluteSystemPathBuf::try_from(self.root_path().as_path())
            .expect("an absolute clone path")
    }
}

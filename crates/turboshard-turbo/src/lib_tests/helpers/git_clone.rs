//! Runs git for the tests: committing a workspace and cloning it.

use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use turbopath::AbsoluteSystemPathBuf;

use super::test_failure::TestFailure;

/// Runs `git` with `args` in `dir`.
pub(crate) fn run_git(dir: &Path, args: &[&str]) -> Result<(), TestFailure> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(TestFailure::Command(format!("git {}", args.join(" "))))
    }
}

/// Stages and commits everything in `dir`.
pub(crate) fn commit_all(dir: &Path) -> Result<(), TestFailure> {
    run_git(dir, &["add", "-A"])?;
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
    )
}

/// A clone of a repository in a temporary directory of its own.
pub(crate) struct GitClone(TempDir);

impl GitClone {
    /// Clones `from` into a new temporary directory.
    pub(crate) fn clone_repository(from: &Path) -> Result<Self, TestFailure> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(TestFailure::Command("git clone".to_owned()));
        }
        Ok(Self(dir))
    }

    /// Returns the directory that the repository was cloned into.
    pub(crate) fn root_path(&self) -> PathBuf {
        self.0.path().join("clone")
    }

    /// Returns the clone's root as an absolute path that turbo takes.
    pub(crate) fn turbo_root(
        &self,
    ) -> Result<AbsoluteSystemPathBuf, TestFailure> {
        Ok(AbsoluteSystemPathBuf::try_from(self.root_path().as_path())?)
    }
}

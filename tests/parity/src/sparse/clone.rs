//! Clones of a repository, whole or sparse, in directories of their own.

use std::path::Path;
use std::process::{Command, Stdio};

use tempfile::TempDir;
use turbopath::AbsoluteSystemPathBuf;

use crate::error::ParityError;

/// A clone of a repository, in a directory of its own.
#[derive(Debug)]
pub(crate) struct SparseClone(TempDir);

impl SparseClone {
    /// Clones `from` and checks out only what the non-cone `patterns` name.
    pub(crate) fn clone_patterns(
        from: &Path,
        patterns: &[String],
    ) -> Result<Self, ParityError> {
        let clone = Self::clone_whole_without_checkout(from)?;
        let target = clone.0.path().join("clone");
        let select = ["sparse-checkout", "set", "--no-cone"].map(String::from);
        let select: Vec<String> =
            select.into_iter().chain(patterns.iter().cloned()).collect();
        let checkout = ["checkout", "-q"].map(String::from).to_vec();
        Self::run_git(&target, &select)?;
        Self::run_git(&target, &checkout)?;
        Ok(clone)
    }

    /// Clones `from` whole, as a job without a sparse checkout does.
    pub(crate) fn clone_whole(from: &Path) -> Result<Self, ParityError> {
        let clone = Self::clone_whole_without_checkout(from)?;
        let target = clone.0.path().join("clone");
        let checkout = ["checkout", "-q"].map(String::from).to_vec();
        Self::run_git(&target, &checkout)?;
        Ok(clone)
    }

    /// The clone's root.
    pub(crate) fn find_root(
        &self,
    ) -> Result<AbsoluteSystemPathBuf, ParityError> {
        let path = self.0.path().join("clone");
        Ok(AbsoluteSystemPathBuf::try_from(path.as_path())?)
    }

    /// Clones `from` without checking anything out.
    fn clone_whole_without_checkout(from: &Path) -> Result<Self, ParityError> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let args = ["clone", "-q", "--no-checkout"].map(String::from);
        let args: Vec<String> = args
            .into_iter()
            .chain([from, &target].map(|path| path.display().to_string()))
            .collect();
        Self::run_git(from, &args)?;
        Ok(Self(dir))
    }

    /// Runs `git` with `args` in `dir`.
    fn run_git(dir: &Path, args: &[String]) -> Result<(), ParityError> {
        let status = Command::new("git")
            .args(args)
            .current_dir(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| ParityError::Setup(format!("git {args:?} failed")))
    }
}

//! Git, run in a directory.

use std::path::Path;
use std::process::Command;

use super::CaseError;

/// Runs git for a case.
pub(crate) struct GitRunner;

impl GitRunner {
    /// Runs `git` with `args` in `dir`.
    pub(crate) fn run_git(dir: &Path, args: &[&str]) -> Result<(), CaseError> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        status.success().then_some(()).ok_or_else(|| {
            CaseError::Command(format!("git {}", args.join(" ")))
        })
    }

    /// Initializes the repository, stages and commits everything.
    pub(crate) fn init_and_commit(dir: &Path) -> Result<(), CaseError> {
        Self::run_git(dir, &["init", "-q", "-b", "main"])?;
        Self::commit_all(dir)
    }

    /// Stages and commits everything.
    pub(crate) fn commit_all(dir: &Path) -> Result<(), CaseError> {
        Self::run_git(dir, &["add", "-A"])?;
        let mut args = ["-c", "user.name=t", "-c", "user.email=t@t"].to_vec();
        args.extend(["-c", "commit.gpgsign=false", "commit", "-q"]);
        args.extend(["--allow-empty", "-m", "case"]);
        Self::run_git(dir, &args)
    }

    /// Clones `from` to `target`.
    pub(crate) fn clone_of(
        from: &Path,
        target: &Path,
    ) -> Result<(), CaseError> {
        let status = Command::new("git")
            .args(["clone", "-q"])
            .arg(from)
            .arg(target)
            .status()?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| CaseError::Command("git clone".to_owned()))
    }
}

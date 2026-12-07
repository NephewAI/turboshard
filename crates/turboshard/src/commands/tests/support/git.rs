//! Test helpers that run git in a directory.

use std::path::Path;
use std::process::Command;

use super::CaseError;

/// Runs `git` with `args` in `dir`.
pub(crate) fn run_git(dir: &Path, args: &[&str]) -> Result<(), CaseError> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| CaseError::msg(format!("git {}", args.join(" "))))
}

/// Initializes the repository, then stages and commits everything.
pub(crate) fn init_and_commit(dir: &Path) -> Result<(), CaseError> {
    run_git(dir, &["init", "-q", "-b", "main"])?;
    commit_all(dir)
}

/// Stages and commits everything.
pub(crate) fn commit_all(dir: &Path) -> Result<(), CaseError> {
    run_git(dir, &["add", "-A"])?;
    let mut args = ["-c", "user.name=t", "-c", "user.email=t@t"].to_vec();
    args.extend(["-c", "commit.gpgsign=false", "commit", "-q"]);
    args.extend(["--allow-empty", "-m", "case"]);
    run_git(dir, &args)
}

/// Clones the repository at `from` into `target`.
pub(crate) fn clone_repository(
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
        .ok_or_else(|| CaseError::msg("git clone"))
}

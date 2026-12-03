//! Git in a directory.

use std::path::Path;
use std::process::Command;

use super::CaseError;

/// Runs `git` with `args` in `dir`.
fn run_git(dir: &Path, args: &[&str]) -> Result<(), CaseError> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(CaseError::Wrong(format!("git {}", args.join(" "))))
    }
}

/// Initializes the repository, stages and commits everything.
pub fn init_and_commit_workspace(dir: &Path) -> Result<(), CaseError> {
    run_git(dir, &["init", "-q", "-b", "main"])?;
    run_git(dir, &["add", "-A"])?;
    let identity = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut args = Vec::from(identity);
    args.extend(["-c", "commit.gpgsign=false"]);
    args.extend(["commit", "-q", "-m", "case"]);
    run_git(dir, &args)
}

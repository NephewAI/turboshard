//! The git commands that the SIGTERM workspace needs, run in a directory.

use std::path::Path;
use std::process::Command;

/// Runs `git` with `args` in the directory `dir`.
fn run_git(dir: &Path, args: &[&str]) -> eyre::Result<()> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(eyre::eyre!("git {}", args.join(" ")))
    }
}

/// Initializes the repository, then stages and commits every file.
pub fn init_and_commit_workspace(dir: &Path) -> eyre::Result<()> {
    run_git(dir, &["init", "-q", "-b", "main"])?;
    run_git(dir, &["add", "-A"])?;
    let identity = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut args = Vec::from(identity);
    args.extend(["-c", "commit.gpgsign=false"]);
    args.extend(["commit", "-q", "-m", "case"]);
    run_git(dir, &args)
}

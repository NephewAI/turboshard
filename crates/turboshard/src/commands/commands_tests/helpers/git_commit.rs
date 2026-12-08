//! Runs `git` in a directory to commit what a test wrote there.

use std::io;
use std::path::Path;
use std::process::Command;

/// Runs `git` with `args` in `dir`.
fn run_git(dir: &Path, args: &[&str]) -> io::Result<()> {
    let status = Command::new("git").arg("-C").arg(dir).args(args).status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| io::Error::other(format!("git {}", args.join(" "))))
}

/// Initializes the repository, then stages and commits everything.
pub(crate) fn init_and_commit(dir: &Path) -> io::Result<()> {
    run_git(dir, &["init", "-q", "-b", "main"])?;
    commit_all(dir)
}

/// Stages everything and commits it, even when nothing changed.
pub(crate) fn commit_all(dir: &Path) -> io::Result<()> {
    run_git(dir, &["add", "-A"])?;
    let mut args = ["-c", "user.name=t", "-c", "user.email=t@t"].to_vec();
    args.extend(["-c", "commit.gpgsign=false", "commit", "-q"]);
    args.extend(["--allow-empty", "-m", "case"]);
    run_git(dir, &args)
}

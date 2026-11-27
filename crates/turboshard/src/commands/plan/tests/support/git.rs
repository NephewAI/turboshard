//! Git, run in a directory.

use std::path::Path;
use std::process::Command;

use super::Failure;

/// Runs git for a case.
pub(super) struct Git;

impl Git {
    /// Runs `git` with `args` in `dir`.
    pub(super) fn run(dir: &Path, args: &[&str]) -> Result<(), Failure> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Failure::Command(format!("git {}", args.join(" "))))
        }
    }

    /// Stages and commits everything.
    pub(super) fn commit(dir: &Path) -> Result<(), Failure> {
        Self::run(dir, &["add", "-A"])?;
        let mut args = ["-c", "user.name=t", "-c", "user.email=t@t"].to_vec();
        args.extend(["-c", "commit.gpgsign=false", "commit", "-q"]);
        args.extend(["--allow-empty", "-m", "case"]);
        Self::run(dir, &args)
    }

    /// Clones `from` to `target`.
    pub(super) fn clone_of(from: &Path, target: &Path) -> Result<(), Failure> {
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(target)
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Failure::Command("git clone".to_owned()))
        }
    }
}

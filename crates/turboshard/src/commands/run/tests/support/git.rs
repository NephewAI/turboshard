//! Git in a directory.

use std::path::Path;
use std::process::Command;

use super::CaseError;

/// Runs git in a directory.
pub(super) struct Git;

impl Git {
    /// Runs `git` with `args` in `dir`.
    pub(super) fn run(dir: &Path, args: &[&str]) -> Result<(), CaseError> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(CaseError::Command(format!("git {}", args.join(" "))))
        }
    }

    /// Initializes the repository, stages and commits everything.
    pub(super) fn commit(dir: &Path) -> Result<(), CaseError> {
        Self::run(dir, &["init", "-q", "-b", "main"])?;
        Self::run(dir, &["add", "-A"])?;
        let identity = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let sign = ["-c", "commit.gpgsign=false"];
        let mut args = Vec::from(identity);
        args.extend(sign);
        args.extend(["commit", "-q", "-m", "case"]);
        Self::run(dir, &args)
    }
}

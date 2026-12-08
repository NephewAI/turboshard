//! Clones a repository that a test committed.

use std::io;
use std::path::Path;
use std::process::Command;

/// Clones the repository at `from` into `target`.
pub(crate) fn clone_repository(from: &Path, target: &Path) -> io::Result<()> {
    let status = Command::new("git")
        .args(["clone", "-q"])
        .arg(from)
        .arg(target)
        .status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| io::Error::other("git clone"))
}

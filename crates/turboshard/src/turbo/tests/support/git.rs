use std::path::Path;
use std::process::Command;

use turbopath::AbsoluteSystemPathBuf;

use super::failure::Failure;

/// Runs git in a directory.
pub(in crate::turbo) struct Git;

impl Git {
    /// Runs `git` with `args` in `dir`.
    pub(in crate::turbo) fn run(
        dir: &Path,
        args: &[&str],
    ) -> Result<(), Failure> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Failure::Command(format!("git {}", args.join(" "))))
        }
    }

    /// Stages and commits everything.
    pub(in crate::turbo) fn commit(dir: &Path) -> Result<(), Failure> {
        Self::run(dir, &["add", "-A"])?;
        Self::run(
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

    /// Clones `from` into a new temp dir.
    pub(in crate::turbo) fn clone_of(
        from: &Path,
    ) -> Result<tempfile::TempDir, Failure> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(Failure::Command("git clone".to_owned()));
        }
        Ok(dir)
    }

    /// A clone's root as turbo takes it.
    pub(in crate::turbo) fn clone_root(
        clone: &tempfile::TempDir,
    ) -> Result<AbsoluteSystemPathBuf, Failure> {
        Ok(AbsoluteSystemPathBuf::try_from(
            clone.path().join("clone").as_path(),
        )?)
    }

    /// An empty temp dir.
    pub(in crate::turbo) fn scratch() -> Result<tempfile::TempDir, Failure> {
        Ok(tempfile::tempdir()?)
    }
}

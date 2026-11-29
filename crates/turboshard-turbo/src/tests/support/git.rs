use std::path::Path;
use std::process::Command;

use turbopath::AbsoluteSystemPathBuf;

use super::failure::TestFailure;

/// Runs git in a directory.
pub(crate) struct GitFixture;

impl GitFixture {
    /// Runs `git` with `args` in `dir`.
    pub(crate) fn run_git(
        dir: &Path,
        args: &[&str],
    ) -> Result<(), TestFailure> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(TestFailure::Command(format!("git {}", args.join(" "))))
        }
    }

    /// Stages and commits everything.
    pub(crate) fn commit_all(dir: &Path) -> Result<(), TestFailure> {
        Self::run_git(dir, &["add", "-A"])?;
        Self::run_git(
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
    pub(crate) fn clone_of(
        from: &Path,
    ) -> Result<tempfile::TempDir, TestFailure> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(TestFailure::Command("git clone".to_owned()));
        }
        Ok(dir)
    }

    /// A clone's root as turbo takes it.
    pub(crate) fn clone_root(
        clone: &tempfile::TempDir,
    ) -> Result<AbsoluteSystemPathBuf, TestFailure> {
        Ok(AbsoluteSystemPathBuf::try_from(
            clone.path().join("clone").as_path(),
        )?)
    }

    /// An empty temp dir.
    pub(crate) fn make_scratch_dir() -> Result<tempfile::TempDir, TestFailure> {
        Ok(tempfile::tempdir()?)
    }
}

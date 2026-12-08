//! Test code for a committed workspace with its own cache team and GitHub
//! owner.

use std::fs;
use std::path::PathBuf;

use super::Failure;
use super::PlanWorkspace;
use crate::commands::commands_tests::command_cases::git::commit_all;
use crate::commands::commands_tests::command_cases::mock::MockCase;

/// A workspace that is written to disk.
pub(crate) struct PlanCase {
    /// The temporary directory that holds the checkout and the runner's temp
    /// directory.
    pub(super) dir: tempfile::TempDir,
    /// The number of this case, which appears in every package name, team and
    /// owner.
    pub(crate) id: usize,
}

impl PlanCase {
    /// Writes the workspace under a new temporary directory and commits it.
    pub(crate) fn open_case(
        workspace: &PlanWorkspace,
    ) -> Result<Self, Failure> {
        let id = MockCase::open_mock_case().0;
        let dir = tempfile::tempdir()?;
        let case = Self { dir, id };
        fs::create_dir_all(case.checkout_root())?;
        workspace.write_into(&case.checkout_root(), id)?;
        Ok(case)
    }

    /// Gives the checkout path.
    pub(crate) fn checkout_root(&self) -> PathBuf {
        self.dir.path().join("repo")
    }

    /// Replaces a file of the checkout and commits the change.
    pub(crate) fn write(
        &self,
        relative: &str,
        text: &str,
    ) -> Result<(), Failure> {
        let path = self.checkout_root().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
        commit_all(&self.checkout_root())
    }

    /// Writes a file in the runner's temp directory, where values are staged,
    /// and gives its path.
    pub(crate) fn write_temp(
        &self,
        name: &str,
        text: &str,
    ) -> Result<PathBuf, Failure> {
        let temp = self.dir.path().join("temp");
        fs::create_dir_all(&temp)?;
        let path = temp.join(name);
        fs::write(&path, text)?;
        Ok(path)
    }

    /// Gives the mock case that this case's number names.
    pub(super) const fn mock_case(&self) -> MockCase {
        MockCase(self.id)
    }

    /// Gives the owner that this case's GitHub mock answers for.
    pub(super) fn owner_name(&self) -> String {
        format!("case{}", self.id)
    }
}

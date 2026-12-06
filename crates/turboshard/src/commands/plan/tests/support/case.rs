//! A committed workspace with its own cache team and GitHub owner.

use std::fs;
use std::path::PathBuf;

use super::Failure;
use super::PlanWorkspace;
use crate::commands::tests::support::git::commit_all;
use crate::commands::tests::support::mock::MockCase;

/// A written workspace.
pub(crate) struct PlanCase {
    /// The temp directory holding the checkout and the runner's temp.
    pub(super) dir: tempfile::TempDir,
    /// This case's number, in every package name, team and owner.
    pub(crate) id: usize,
}

impl PlanCase {
    /// Writes the workspace under a new temp dir and commits it.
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

    /// The checkout.
    pub(crate) fn checkout_root(&self) -> PathBuf {
        self.dir.path().join("repo")
    }

    /// Replaces a file of the checkout and commits.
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

    /// Writes a file in the runner's temp, where values are staged; its path.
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

    /// The mock case this case's number names.
    pub(super) const fn mock_case(&self) -> MockCase {
        MockCase(self.id)
    }

    /// The owner this case's GitHub mock answers for.
    pub(super) fn owner_name(&self) -> String {
        format!("case{}", self.id)
    }
}

//! A committed workspace with its own cache team and GitHub owner.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::Failure;
use super::Workspace;
use crate::commands::tests::support::git::GitRunner;

/// How many cases this process opened.
static CASES: AtomicUsize = AtomicUsize::new(0);

/// A written workspace.
pub(in crate::commands::plan::tests) struct Case {
    /// The temp directory holding the checkout and the runner's temp.
    pub(super) dir: tempfile::TempDir,
    /// This case's number, in every package name, team and owner.
    pub(in crate::commands::plan::tests) id: usize,
}

impl Case {
    /// Writes the workspace under a new temp dir and commits it.
    pub(in crate::commands::plan::tests) fn open(
        workspace: &Workspace,
    ) -> Result<Self, Failure> {
        let id = CASES.fetch_add(1, Ordering::Relaxed);
        let dir = tempfile::tempdir()?;
        let case = Self { dir, id };
        fs::create_dir_all(case.root())?;
        workspace.write_into(&case.root(), id)?;
        Ok(case)
    }

    /// The checkout.
    pub(in crate::commands::plan::tests) fn root(&self) -> PathBuf {
        self.dir.path().join("repo")
    }

    /// Replaces a file of the checkout and commits.
    pub(in crate::commands::plan::tests) fn write(
        &self,
        relative: &str,
        text: &str,
    ) -> Result<(), Failure> {
        let path = self.root().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
        GitRunner::commit_all(&self.root())
    }

    /// Writes a file in the runner's temp, where values are staged; its path.
    pub(in crate::commands::plan::tests) fn write_temp(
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

    /// The owner this case's GitHub mock answers for.
    pub(super) fn owner_name(&self) -> String {
        format!("case{}", self.id)
    }
}

//! A temporary directory for one repository and the files its links reach.

use std::{fs, path::PathBuf};

use tempfile::TempDir;

/// A temporary directory with a `repo` to write and an `outside` for links.
#[derive(Debug)]
pub struct ScratchDirectory(TempDir);

impl ScratchDirectory {
    /// A new directory whose `outside` holds one file.
    pub fn new() -> std::io::Result<Self> {
        let directory = tempfile::tempdir()?;
        let outside = directory.path().join("outside");
        fs::create_dir_all(&outside)?;
        fs::write(outside.join("elsewhere.ts"), "export {}")?;
        Ok(Self(directory))
    }

    /// Where the repository is written.
    #[must_use]
    pub fn repo_path(&self) -> PathBuf {
        self.0.path().join("repo")
    }

    /// A directory beside the repository that links may reach.
    #[must_use]
    pub fn outside_path(&self) -> PathBuf {
        self.0.path().join("outside")
    }
}

//! A scratch repository to run setups in, with real `bash` and `node`.

use std::io;
use std::path::PathBuf;

use super::capture::Capture;
use crate::actions::setups::BaseEnv;
use crate::environment::{VarName, VarValue};

/// A temporary repository with a runner's temp and tool cache beside it.
pub(in super::super) struct Repo {
    /// Holds everything, removed on drop.
    pub(super) dir: tempfile::TempDir,
    /// What setups print.
    pub(super) log: Capture,
}

impl Repo {
    /// An empty repository.
    pub(in super::super) fn new() -> io::Result<Self> {
        let repo = Self {
            dir: tempfile::tempdir()?,
            log: Capture::default(),
        };
        for sub in ["work", "temp", "tools"] {
            std::fs::create_dir_all(repo.dir.path().join(sub))?;
        }
        Ok(repo)
    }

    /// The checkout.
    pub(in super::super) fn work(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    /// Writes a file in the checkout, making directories.
    pub(in super::super) fn write(
        &self,
        relative: &str,
        text: &str,
    ) -> io::Result<()> {
        let path = self.work().join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)
    }

    /// Reads a file of the checkout.
    pub(in super::super) fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.work().join(relative)).unwrap_or_default()
    }

    /// Everything the setups printed.
    pub(in super::super) fn printed(&self) -> String {
        self.log.contents()
    }
}

impl Repo {
    /// The variables a run step starts with: `PATH`, temp and work.
    pub(in super::super) fn runner_env(&self) -> BaseEnv {
        let dir = self.dir.path();
        let path = option_env!("PATH").unwrap_or("/usr/bin:/bin");
        let shown = |name: &str| dir.join(name).display().to_string();
        [
            ("PATH", path.to_owned()),
            ("RUNNER_TEMP", shown("temp")),
            ("GITHUB_WORKSPACE", shown("work")),
        ]
        .into_iter()
        .map(|(k, v)| (VarName::from(k), VarValue::from(v)))
        .collect()
    }
}

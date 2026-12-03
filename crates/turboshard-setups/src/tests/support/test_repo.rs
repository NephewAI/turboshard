//! A scratch repository to run setups in, with real `bash` and `node`.

use std::io;
use std::path::PathBuf;

use super::output_capture::OutputCapture;
use crate::BaseEnv;

/// A temporary repository with a runner's temp and tool cache beside it.
pub(in super::super) struct TestRepo {
    /// Holds everything, removed on drop.
    pub(super) dir: tempfile::TempDir,
    /// What setups print.
    pub(super) log: OutputCapture,
}

impl TestRepo {
    /// An empty repository.
    pub(in super::super) fn new() -> io::Result<Self> {
        let repo = Self {
            dir: tempfile::tempdir()?,
            log: OutputCapture::default(),
        };
        for sub in ["work", "temp", "tools"] {
            std::fs::create_dir_all(repo.dir.path().join(sub))?;
        }
        Ok(repo)
    }

    /// The checkout.
    pub(in super::super) fn work_dir(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    /// Writes a file in the checkout, making directories.
    pub(in super::super) fn write_file(
        &self,
        relative: &str,
        text: &str,
    ) -> io::Result<()> {
        let path = self.work_dir().join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)
    }

    /// Reads a file of the checkout.
    pub(in super::super) fn read_file(&self, relative: &str) -> String {
        std::fs::read_to_string(self.work_dir().join(relative))
            .unwrap_or_default()
    }

    /// Everything the setups printed.
    pub(in super::super) fn printed_output(&self) -> String {
        self.log.read_contents()
    }
}

impl TestRepo {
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
        .map(|(k, v)| (String::from(k), v))
        .collect()
    }
}

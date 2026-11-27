//! A scratch repository to run setups in, with real `bash` and `node`.

use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;

use turboshard_plan::CapName;

use super::capture::Capture;
use super::scene::Scene;
use crate::actions::setups::{Setup, SetupPlan, Setups};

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

    /// Checks the setups and starts those `needs` names.
    pub(in super::super) fn start(
        &self,
        setups: Vec<Setup>,
        needs: &[&str],
    ) -> io::Result<Setups> {
        let plan =
            SetupPlan::check(setups, &self.work()).map_err(io::Error::other)?;
        let needs: BTreeSet<CapName> =
            needs.iter().map(|n| CapName::from(*n)).collect();
        Ok(Setups::start(&plan, &needs, Scene(self).contexts()?))
    }
}

//! This module holds a scratch repository in which tests run setups, with real
//! `bash` and `node`.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Once;

use tokio::signal::unix::{SignalKind, signal};

use turboshard_plan::{CapName, TaskKey};

use super::scene_builder::SceneBuilder;
use super::{OutputCapture, pick_caps};
use crate::{BaseEnv, RunningSetups, SetupContexts, SetupPlan, SetupRecipe};

/// A temporary repository with a runner's temp and tool cache directories
/// beside it.
pub(crate) struct TestRepo {
    /// The directory that holds everything, which is removed on drop.
    pub(crate) dir: tempfile::TempDir,
    /// What the setups print.
    pub(crate) log: OutputCapture,
}

impl TestRepo {
    /// Creates an empty repository.
    pub(crate) fn new() -> io::Result<Self> {
        let repo = Self {
            dir: tempfile::tempdir()?,
            log: OutputCapture::default(),
        };
        ["work", "temp", "tools"].iter().try_for_each(|sub| {
            std::fs::create_dir_all(repo.dir.path().join(sub))
        })?;
        Ok(repo)
    }

    /// Returns the checkout directory.
    pub(crate) fn work_dir(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    /// Writes a file in the checkout and makes its directories.
    pub(crate) fn write_file(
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
    pub(crate) fn read_file(&self, relative: &str) -> String {
        std::fs::read_to_string(self.work_dir().join(relative))
            .unwrap_or_default()
    }

    /// Returns everything that the setups printed.
    pub(crate) fn printed_output(&self) -> String {
        self.log.read_contents()
    }

    /// Returns the printed lines that start with `prefix`.
    pub(crate) fn printed_lines(&self, prefix: &str) -> Vec<String> {
        let printed = self.printed_output();
        let lines = printed.lines().filter(|line| line.starts_with(prefix));
        lines.map(str::to_owned).collect()
    }

    /// Returns the variables that a run step starts with: `PATH`, temp and
    /// work.
    pub(crate) fn runner_env(&self) -> BaseEnv {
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

    /// Copies one of this repository's `.github/actions` into the checkout.
    pub(crate) fn copy_actions(&self, name: &str) -> io::Result<()> {
        let from = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/actions")
            .join(name);
        let to = self.work_dir().join(".github/actions").join(name);
        copy_dir_tree(&from, &to)
    }

    /// Checks the setups and starts those that `needs` names on a Linux runner.
    pub(crate) fn start_setups(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
    ) -> RunningSetups {
        let contexts = SceneBuilder::from_repo(self).build_contexts().unwrap();
        Self::start_setups_with(setups, needs, contexts)
    }

    /// Checks the setups and starts those that `needs` names in `contexts`.
    pub(crate) fn start_setups_with(
        setups: Vec<SetupRecipe>,
        needs: &[&str],
        contexts: SetupContexts,
    ) -> RunningSetups {
        Self::start_held_setups_with(setups, needs, &BTreeMap::new(), contexts)
    }

    /// Starts the setups that `needs` names in `contexts`, each held back
    /// until the tasks `holds` lists for it have ended.
    pub(crate) fn start_held_setups_with(
        setups: Vec<SetupRecipe>,
        needs: &[&str],
        holds: &BTreeMap<CapName, BTreeSet<TaskKey>>,
        contexts: SetupContexts,
    ) -> RunningSetups {
        listen_for_signals();
        let plan = SetupPlan::check_setups(setups).unwrap();
        let needs: BTreeSet<CapName> = pick_caps(needs);
        RunningSetups::start_needed(
            &plan,
            &needs,
            &BTreeSet::new(),
            holds,
            contexts,
        )
    }

    /// Starts the setups that `needs` names and waits until they are ready.
    pub(crate) async fn run_ready(
        &self,
        setups: Vec<SetupRecipe>,
        needs: &[&str],
    ) -> RunningSetups {
        let running = self.start_setups(setups, needs);
        running.wait_for(&pick_caps(needs)).await.unwrap();
        running
    }
}

/// Handles SIGINT and SIGTERM for the rest of the process, as turboshard does,
/// so that a step starts with their default dispositions.
fn listen_for_signals() {
    static LISTENING: Once = Once::new();
    LISTENING.call_once(|| {
        for kind in [SignalKind::interrupt(), SignalKind::terminate()] {
            std::mem::forget(signal(kind).unwrap());
        }
    });
}

/// Copies a directory tree.
fn copy_dir_tree(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    std::fs::read_dir(from)?.try_for_each(|entry| {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_tree(&entry.path(), &target)
        } else {
            std::fs::copy(entry.path(), target).map(drop)
        }
    })
}

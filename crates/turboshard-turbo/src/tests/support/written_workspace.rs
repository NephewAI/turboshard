use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use turbopath::AbsoluteSystemPathBuf;

use super::test_failure::TestFailure;
use crate::cache::CacheMock;
use crate::graph::{
    GraphWalk, LoadOptions, LoadedGraph, PackageManagerCheck, TaskGraph,
};
use crate::settings::TurboSettings;
use crate::shard::ShardOptions;

/// How many workspaces this process wrote.
static CASES: AtomicUsize = AtomicUsize::new(0);

/// A workspace written to disk and committed.
pub(crate) struct WrittenWorkspace {
    /// The temp directory.
    pub(crate) dir: tempfile::TempDir,
    /// This case's number, in every package name.
    pub(crate) case: usize,
}

impl WrittenWorkspace {
    /// An empty temp directory and a new case number.
    pub(crate) fn create_empty() -> Result<Self, TestFailure> {
        Ok(Self {
            dir: tempfile::tempdir()?,
            case: CASES.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// The repository root.
    pub(crate) fn root_dir(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// The root as turbo takes it.
    pub(crate) fn turbo_root(
        &self,
    ) -> Result<AbsoluteSystemPathBuf, TestFailure> {
        Ok(AbsoluteSystemPathBuf::try_from(self.dir.path())?)
    }

    /// Turbo's settings: the shared mock, and the case's own team.
    pub(crate) fn turbo_settings(&self) -> TurboSettings {
        let vars = [
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", format!("team_case_{}", self.case)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// Options that list `build` and `test` of every package.
    pub(crate) fn load_options(&self, walk: GraphWalk) -> LoadOptions {
        LoadOptions {
            tasks: vec![String::from("build"), String::from("test")],
            walk,
            affected_base: None,
            settings: self.turbo_settings(),
            package_manager: PackageManagerCheck::Required,
            staging: self.root_dir(),
        }
    }

    /// Loads turbo's graph at `root` with `walk`.
    pub(crate) async fn load_graph(
        &self,
        root: &Path,
        walk: GraphWalk,
    ) -> Result<LoadedGraph, TestFailure> {
        let root = AbsoluteSystemPathBuf::try_from(root)?;
        Ok(TaskGraph::load_graph(root, self.load_options(walk)).await?)
    }

    /// The options every shard of the case runs with.
    pub(crate) fn shard_options(&self) -> ShardOptions {
        ShardOptions {
            settings: self.turbo_settings(),
            ..ShardOptions::default()
        }
    }
}

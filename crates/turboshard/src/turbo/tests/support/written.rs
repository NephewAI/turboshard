use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use turbopath::AbsoluteSystemPathBuf;

use super::failure::Failure;
use super::mock::Mock;
use crate::environment::{VarName, VarValue};
use crate::turbo::graph::{
    Graph, LoadOptions, Loaded, PackageManagerCheck, RequestedTask, Walk,
};
use crate::turbo::settings::TurboSettings;
use crate::turbo::shard::ShardOptions;

/// How many workspaces this process wrote.
static CASES: AtomicUsize = AtomicUsize::new(0);

/// A workspace written to disk and committed.
pub(in crate::turbo) struct Written {
    /// The temp directory.
    pub(in crate::turbo) dir: tempfile::TempDir,
    /// This case's number, in every package name.
    pub(in crate::turbo) case: usize,
}

impl Written {
    /// An empty directory and a case number, to write a workspace into.
    pub(in crate::turbo) fn mock_only() -> Result<Self, Failure> {
        Ok(Self {
            dir: tempfile::tempdir()?,
            case: CASES.fetch_add(1, Ordering::Relaxed),
        })
    }

    /// The repository root.
    pub(in crate::turbo) fn root(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// The root as turbo takes it.
    pub(in crate::turbo) fn turbo_root(
        &self,
    ) -> Result<AbsoluteSystemPathBuf, Failure> {
        Ok(AbsoluteSystemPathBuf::try_from(self.dir.path())?)
    }

    /// Turbo's settings: the shared mock, and the case's own team.
    pub(in crate::turbo) fn settings(&self) -> TurboSettings {
        let vars = [
            ("TURBO_API", format!("http://127.0.0.1:{}", Mock::port())),
            ("TURBO_TEAMID", format!("team_case_{}", self.case)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        TurboSettings::from_pairs(
            vars.into_iter().map(|(name, value)| {
                (VarName::from(name), VarValue::from(value))
            }),
        )
    }

    /// Options that list `build` and `test` of every package.
    pub(in crate::turbo) fn options(&self, walk: Walk) -> LoadOptions {
        LoadOptions {
            tasks: vec![
                RequestedTask::from("build"),
                RequestedTask::from("test"),
            ],
            walk,
            affected_base: None,
            settings: self.settings(),
            package_manager: PackageManagerCheck::Required,
        }
    }

    /// Loads turbo's graph at `root` with `walk`.
    pub(in crate::turbo) async fn load(
        &self,
        root: &Path,
        walk: Walk,
    ) -> Result<Loaded, Failure> {
        let root = AbsoluteSystemPathBuf::try_from(root)?;
        Ok(Graph::load(root, self.options(walk)).await?)
    }

    /// The options every shard of the case runs with.
    pub(in crate::turbo) fn shard_options(&self) -> ShardOptions {
        ShardOptions {
            settings: self.settings(),
            ..ShardOptions::default()
        }
    }
}

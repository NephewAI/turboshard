//! A workspace written to disk and committed.

use tempfile::TempDir;
use turboshard_plan::{CapFlag, CapName, MatrixEntry, TaskKey};
use turboshard_turbo::AbsoluteSystemPathBuf;

use super::shard::OneShard;
use super::{CaseError, GeneratedRepo};
use crate::commands::tests::support::mock::{MockCase, RuntimeBlock};
use turboshard_turbo::graph::{
    GraphWalk, LoadOptions, PackageManagerCheck, TaskGraph,
};
use turboshard_turbo::settings::TurboSettings;

/// A workspace written to disk and committed.
pub(crate) struct Written {
    /// The temp directory.
    pub(super) dir: TempDir,
    /// This case.
    pub(super) case: MockCase,
    /// The workspace it came from.
    pub(super) repo: GeneratedRepo,
    /// This workspace's number, in every package name.
    number: usize,
}

impl Written {
    /// A written workspace.
    pub(super) const fn new(
        dir: TempDir,
        case: MockCase,
        repo: GeneratedRepo,
        number: usize,
    ) -> Self {
        Self {
            dir,
            case,
            repo,
            number,
        }
    }

    /// The name of package `at` of workspace `number`.
    pub(super) fn package_name(number: usize, at: usize) -> String {
        format!("w{number}-p{at}")
    }

    /// The task of package `at`.
    pub(crate) fn task(&self, at: usize) -> TaskKey {
        TaskKey {
            package: Self::package_name(self.number, at).as_str().into(),
            task: "check".into(),
        }
    }

    /// Every task of the workspace, by package.
    pub(crate) fn tasks(&self) -> Vec<TaskKey> {
        let packages = 0..self.repo.packages.len();
        packages.map(|at| self.task(at)).collect()
    }

    /// An entry with the hashes turbo gives the committed workspace.
    pub(crate) fn entry(
        &self,
        needs: &[(&str, CapFlag)],
    ) -> Result<MatrixEntry, CaseError> {
        let root = AbsoluteSystemPathBuf::try_from(self.dir.path())?;
        let options = LoadOptions {
            tasks: vec![String::from("check")],
            walk: GraphWalk::Shared,
            affected_base: None,
            settings: TurboSettings::from_pairs(self.case.turbo_team_values()),
            package_manager: PackageManagerCheck::Required,
        };
        let loaded =
            RuntimeBlock::run_case(TaskGraph::load_graph(root, options))??;
        let tasks = OneShard::tasks(self.tasks(), &loaded.graph);
        let needs = needs
            .iter()
            .map(|(name, flag)| (CapName::from(*name), *flag))
            .collect();
        Ok(OneShard::entry(tasks, needs))
    }
}

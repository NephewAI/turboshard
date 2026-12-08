//! Test code that writes a workspace to disk and commits it.

use tempfile::TempDir;
use turboshard_plan::{CapFlag, CapName, MatrixEntry, TaskKey};
use turboshard_turbo::AbsoluteSystemPathBuf;

use super::shard::hash_planned_tasks;
use super::{CaseError, GeneratedRepo};
use crate::commands::commands_tests::command_cases::entry::build_matrix_entry;
use crate::commands::commands_tests::command_cases::mock::{
    MockCase, run_case_on_runtime,
};
use turboshard_turbo::TurboSettings;
use turboshard_turbo::{
    GraphWalk, LoadOptions, PackageManagerCheck, TaskGraph,
};

/// A workspace that is written to disk and committed.
pub(crate) struct WrittenWorkspace {
    /// The temporary directory that holds the workspace.
    pub(super) dir: TempDir,
    /// The case that this workspace belongs to.
    pub(super) case: MockCase,
    /// The generated workspace that was written.
    pub(super) repo: GeneratedRepo,
}

impl WrittenWorkspace {
    /// Writes the workspace and commits it.
    pub(super) const fn new(
        dir: TempDir,
        case: MockCase,
        repo: GeneratedRepo,
    ) -> Self {
        Self { dir, case, repo }
    }

    /// Gives the task of package `at`.
    pub(crate) fn package_task(&self, at: usize) -> TaskKey {
        TaskKey {
            package: self.case.package_name(at).as_str().into(),
            task: "check".into(),
        }
    }

    /// Gives every task of the workspace, grouped by package.
    pub(crate) fn package_tasks(&self) -> Vec<TaskKey> {
        let packages = 0..self.repo.packages.len();
        packages.map(|at| self.package_task(at)).collect()
    }

    /// Builds a matrix entry with the hashes that turbo gives the committed
    /// workspace.
    pub(crate) fn shard_entry(
        &self,
        needs: &[(&str, CapFlag)],
    ) -> Result<MatrixEntry, CaseError> {
        let root = AbsoluteSystemPathBuf::try_from(self.dir.path())?;
        let options = LoadOptions {
            tasks: vec![String::from("check")],
            walk: GraphWalk::Shared,
            affected_base: None,
            settings: self
                .case
                .turbo_team_values()
                .into_iter()
                .collect::<TurboSettings>(),
            package_manager: PackageManagerCheck::Required,
            staging: self.dir.path().to_path_buf(),
        };
        let loaded =
            run_case_on_runtime(TaskGraph::load_graph(root, options))??;
        let tasks = hash_planned_tasks(self.package_tasks(), &loaded.graph);
        let needs = needs
            .iter()
            .map(|(name, flag)| (CapName::from(*name), *flag))
            .collect();
        Ok(build_matrix_entry(tasks, needs))
    }
}

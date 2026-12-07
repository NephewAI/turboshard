//! The options a graph load takes and the check for the package manager.

use std::path::PathBuf;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run_opts::ExecutionSelector;

use super::GraphWalk;
use crate::settings::{RunSetup, TurboSettings};

/// # Graph Load Options
///
/// What to load when building turbo's run: the tasks, the walk, the affected
/// base and the turbo settings.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The task names the config lists, written as `turbo run` takes them.
    pub tasks: Vec<String>,
    /// The walk that hashes the tasks' input globs.
    pub walk: GraphWalk,
    /// The git ref that the affected scope diffs against; `None` means every
    /// task is affected.
    pub affected_base: Option<String>,
    /// The `TURBO_*` values that turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// Whether turbo insists on a recognised package manager.
    pub package_manager: PackageManagerCheck,
    /// The directory where the loaded cache stages stored values, such as
    /// `RUNNER_TEMP`.
    pub staging: PathBuf,
}

impl LoadOptions {
    /// Returns these options with the other walk selected.
    pub(super) fn with_other_walk(self) -> Self {
        Self {
            walk: self.walk.other_walk(),
            ..self
        }
    }

    /// Builds the run setup for the repository at `root`, with the tasks
    /// selected and the affected base as turbo's scm base.
    pub(super) fn build_run_setup(
        &self,
        root: AbsoluteSystemPathBuf,
    ) -> RunSetup {
        let tasks = self.tasks.iter().map(|task| task.as_str().to_owned());
        let selector = ExecutionSelector {
            tasks: tasks.collect(),
            affected: self.affected_base.is_some(),
            ..ExecutionSelector::default()
        };
        let mut setup = RunSetup::new(root, self.settings.clone(), selector);
        let base = self.affected_base.as_ref();
        setup.layer.scm_base = base.cloned();
        let skipped = self.package_manager == PackageManagerCheck::Skipped;
        setup.layer.allow_no_package_manager = skipped.then_some(true);
        setup
    }
}

/// # Package Manager Check
///
/// Whether turbo insists on a recognised package manager and its lockfile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PackageManagerCheck {
    /// Turbo requires a recognised package manager, as `turbo run` does.
    #[default]
    Required,
    /// Turbo skips the check, like
    /// `--dangerously-disable-package-manager-check`, for workspaces without a
    /// lockfile.
    Skipped,
}

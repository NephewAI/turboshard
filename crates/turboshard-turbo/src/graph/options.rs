//! What a graph load takes.

use std::path::PathBuf;

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run_opts::ExecutionSelector;

use super::GraphWalk;
use crate::settings::{RunSetup, TurboSettings};

/// What to load: the tasks, the walk, the affected base and the settings.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The tasks the config lists, as `turbo run` takes them.
    pub tasks: Vec<String>,
    /// Which walk answers the input globs.
    pub walk: GraphWalk,
    /// The base of the affected scope; every task is affected without one.
    pub affected_base: Option<String>,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// Whether the package manager check applies.
    pub package_manager: PackageManagerCheck,
    /// Where the loaded cache stages stored values, such as `RUNNER_TEMP`.
    pub staging: PathBuf,
}

impl LoadOptions {
    /// The same options on the other walk.
    pub(super) fn with_other_walk(self) -> Self {
        Self {
            walk: self.walk.other_walk(),
            ..self
        }
    }

    /// The run setup for `root`: the tasks, and the affected base as scm base.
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

/// Whether turbo insists on a recognised package manager and its lockfile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PackageManagerCheck {
    /// As `turbo run` does.
    #[default]
    Required,
    /// `--dangerously-disable-package-manager-check`, for the parity corpus.
    Skipped,
}

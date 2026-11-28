//! What to build.

use turbopath::AbsoluteSystemPathBuf;
use turborepo_run_opts::ExecutionSelector;

use super::{PackageManagerCheck, RequestedTask, Walk};
use crate::environment::GitRef;
use crate::turbo::settings::{RunSetup, TurboSettings};

/// What to build.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The tasks the config lists, as `turbo run` takes them.
    pub tasks: Vec<RequestedTask>,
    /// Which walk answers the input globs.
    pub walk: Walk,
    /// The base of the affected scope; every task is affected without one.
    pub affected_base: Option<GitRef>,
    /// The `TURBO_*` values turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// Whether the package manager check applies.
    pub package_manager: PackageManagerCheck,
}

impl LoadOptions {
    /// The run setup for `root`: the tasks, and the affected base as scm base.
    pub(super) fn setup(&self, root: AbsoluteSystemPathBuf) -> RunSetup {
        let tasks = self.tasks.iter().map(|task| task.as_ref().to_owned());
        let selector = ExecutionSelector {
            tasks: tasks.collect(),
            affected: self.affected_base.is_some(),
            ..ExecutionSelector::default()
        };
        let mut setup = RunSetup::new(root, self.settings.clone(), selector);
        let base = self.affected_base.as_ref();
        setup.layer.scm_base = base.map(|base| base.as_ref().to_owned());
        let skipped = self.package_manager == PackageManagerCheck::Skipped;
        setup.layer.allow_no_package_manager = skipped.then_some(true);
        setup
    }
}

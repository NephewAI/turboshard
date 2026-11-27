//! What a plan hands to turbo and where it stages values.

use turboshard_plan::SelectRun;

use super::planning::Planning;
use crate::environment::GitRef;
use crate::turbo::TurboSettings;
use crate::turbo::cache::Staging;
use crate::turbo::graph::{
    LoadOptions, PackageManagerCheck, RequestedTask, Walk,
};

impl Planning<'_> {
    /// Where values are staged before the cache stores them.
    pub(super) fn staging(&self) -> Staging {
        let temp = self.environment.runner.temp.clone();
        let temp = temp.unwrap_or_else(|| self.workspace.join(".turboshard"));
        std::fs::create_dir_all(&temp).ok();
        Staging(temp)
    }

    /// What turbo builds for the config's tasks.
    pub(super) fn options(&self) -> LoadOptions {
        let select = &self.loaded.config.select;
        let base = match select.run {
            SelectRun::Affected => select
                .base
                .as_ref()
                .map(|base| GitRef::from(base.as_ref()))
                .or_else(|| self.event.base()),
            SelectRun::Misses | SelectRun::All => None,
        };
        let tasks = self.loaded.config.turbo.tasks.iter();
        LoadOptions {
            tasks: tasks
                .map(|task| RequestedTask::from(task.as_ref()))
                .collect(),
            walk: Walk::Shared,
            affected_base: base,
            settings: TurboSettings::from_environment(self.environment),
            package_manager: PackageManagerCheck::Required,
        }
    }
}

//! The dependencies that a shard's matrix entry lists with their hashes.

use std::collections::{BTreeMap, BTreeSet};

use super::renderer::ShardRenderer;
use crate::names::TaskHash;
use crate::tasks::input::TaskKey;

impl ShardRenderer<'_, '_> {
    /// Lists the hash of each task that a task in `runs` depends on but that is
    /// not in `runs`.
    pub(super) fn list_outside_dependencies(
        &self,
        runs: &BTreeSet<usize>,
    ) -> BTreeMap<TaskKey, TaskHash> {
        let tasks =
            runs.iter().filter_map(|at| self.prepared.find_task_at(*at));
        let deps = tasks.flat_map(|(_, task)| task.deps.iter());
        let outside = deps.filter(|dep| !runs.contains(&dep.0));
        outside
            .filter_map(|dep| self.prepared.find_task_at(dep.0))
            .filter_map(|(id, task)| Some((id.clone(), task.hash.clone()?)))
            .collect()
    }
}

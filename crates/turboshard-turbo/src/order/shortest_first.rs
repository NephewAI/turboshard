//! The scheduler: orders ready tasks, gates them on setups, adds env.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use turboshard_plan::{
    CapFlag, CapName, EnvVar, MatrixEntry, Rendered, TaskKey,
};

use super::base_path::BasePath;
use super::exported::ExportStore;
use super::planned::PlannedTask;
use super::task_needs::TaskNeeds;
use crate::readiness::CapabilityReadiness;

/// Orders ready tasks by planned seconds, gates them on setups, adds env.
pub struct ShortestFirst {
    /// The entry's tasks.
    pub(super) planned: BTreeMap<TaskKey, PlannedTask>,
    /// The shard-level environment.
    pub(super) shard_env: BTreeMap<EnvVar, Rendered>,
    /// The setup capabilities the entry turns on.
    on: BTreeSet<CapName>,
    /// What each task needs, within the shard's own, once the run is built.
    pub(super) needs: OnceLock<TaskNeeds>,
    /// Says when capabilities are ready.
    pub(super) readiness: Arc<dyn CapabilityReadiness>,
    /// What each task's setups exported.
    pub(super) exports: Arc<ExportStore>,
    /// The `PATH` the exports' directories go in front of.
    pub(super) base_path: BasePath,
}

impl std::fmt::Debug for ShortestFirst {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShortestFirst")
            .field("planned", &self.planned)
            .finish_non_exhaustive()
    }
}

impl ShortestFirst {
    /// The scheduler for `entry`, each task waiting on `readiness`.
    pub fn new(
        entry: &MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        base_path: BasePath,
    ) -> Self {
        let on = entry
            .needs
            .iter()
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect();
        let planned = entry
            .tasks
            .iter()
            .map(|(key, task)| (key.clone(), PlannedTask::from_task(task)))
            .collect();
        Self {
            planned,
            shard_env: entry.env.clone(),
            on,
            needs: OnceLock::new(),
            readiness,
            exports: Arc::default(),
            base_path,
        }
    }

    /// Sets what each task waits for, once the run is built.
    pub fn set_needs(&self, needs: &TaskNeeds) {
        self.needs.set(needs.restrict_to(&self.on)).ok();
    }

    /// The planned seconds of a task: zero when the entry doesn't list it.
    pub(super) fn task_seconds(&self, key: &TaskKey) -> f64 {
        self.planned.get(key).map_or(0.0, |planned| planned.seconds)
    }
}

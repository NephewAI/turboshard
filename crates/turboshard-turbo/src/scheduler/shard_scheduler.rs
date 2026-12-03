//! The scheduler of one shard run.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use turboshard_plan::{
    CapFlag, CapName, EnvVar, MatrixEntry, Rendered, TaskKey,
};

use super::export_store::ExportStore;
use super::inherited_path::InheritedPath;
use super::planned_task::PlannedTask;
use super::task_needs::TaskNeeds;
use crate::readiness::CapabilityReadiness;

/// Orders ready tasks by planned seconds, gates them on setups, adds env.
pub struct ShardScheduler {
    /// The entry's tasks.
    pub(super) planned: BTreeMap<TaskKey, PlannedTask>,
    /// The shard-level environment.
    pub(super) shard_env: BTreeMap<EnvVar, Rendered>,
    /// The setup capabilities the entry turns on.
    enabled: BTreeSet<CapName>,
    /// What each task needs, within the shard's own, once the run is built.
    pub(super) needs: OnceLock<TaskNeeds>,
    /// Says when capabilities are ready.
    pub(super) readiness: Arc<dyn CapabilityReadiness>,
    /// What each task's setups exported.
    pub(super) exports: Arc<ExportStore>,
    /// The `PATH` the exports' directories go in front of.
    pub(super) inherited_path: InheritedPath,
}

impl std::fmt::Debug for ShardScheduler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShardScheduler")
            .field("planned", &self.planned)
            .finish_non_exhaustive()
    }
}

impl ShardScheduler {
    /// The scheduler for `entry`, each task waiting on `readiness`.
    pub fn new(
        entry: &MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        inherited_path: InheritedPath,
    ) -> Self {
        let enabled = entry
            .needs
            .iter()
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect();
        let planned = entry
            .tasks
            .iter()
            .map(|task| (task.id.clone(), PlannedTask::from(task)))
            .collect();
        Self {
            planned,
            shard_env: entry.env.clone(),
            enabled,
            needs: OnceLock::new(),
            readiness,
            exports: Arc::default(),
            inherited_path,
        }
    }

    /// Sets what each task waits for, once the run is built.
    pub fn set_needs(&self, needs: &TaskNeeds) {
        self.needs.set(needs.restrict_to(&self.enabled)).ok();
    }

    /// The planned seconds of a task: zero when the entry doesn't list it.
    pub(super) fn task_seconds(&self, key: &TaskKey) -> f64 {
        self.planned.get(key).map_or(0.0, |planned| planned.seconds)
    }
}

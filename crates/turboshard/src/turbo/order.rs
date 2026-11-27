//! Shortest first: the fork's scheduler, by the plan's seconds, gated on setups.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};

use turborepo_engine::{Gate, GateFailure, Scheduler};
use turborepo_task_id::TaskId;
use turboshard_plan::{CapName, EnvVar, Flag, MatrixEntry, Rendered, TaskKey};

use crate::environment::{VarName, VarValue};
use crate::readiness::{Exports, Readiness};

/// What the entry says of one task.
#[derive(Debug, Clone, Default)]
struct Planned {
    /// Planned seconds; a task the entry doesn't list is a cache hit and counts as zero.
    seconds: f64,
    /// The overlay environment of this task.
    overlay: BTreeMap<EnvVar, Rendered>,
}

/// Where the tasks' `PATH` starts, which only the environment knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BasePath(pub Option<VarValue>);

/// The capabilities each task waits for, from the graph's tags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskNeeds(pub BTreeMap<TaskKey, BTreeSet<CapName>>);

/// What each task's setups exported, shared with its gate future.
type Collected = Arc<Mutex<BTreeMap<TaskKey, Exports>>>;

/// Orders ready tasks by planned seconds, gates them on setups, adds env.
pub struct ShortestFirst {
    /// The entry's tasks.
    planned: BTreeMap<TaskKey, Planned>,
    /// The shard-level environment.
    shard_env: BTreeMap<EnvVar, Rendered>,
    /// The setup capabilities the entry turns on.
    on: BTreeSet<CapName>,
    /// The capabilities each task needs, within the shard's own, once the run is built.
    needs: OnceLock<TaskNeeds>,
    /// Says when capabilities are ready.
    readiness: Arc<dyn Readiness>,
    /// What each task's setups exported, once its gate opened.
    exports: Collected,
    /// The `PATH` the exports' directories go in front of.
    base_path: BasePath,
}

impl std::fmt::Debug for ShortestFirst {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShortestFirst")
            .field("planned", &self.planned)
            .finish_non_exhaustive()
    }
}

impl ShortestFirst {
    /// The scheduler for `entry`, with each task waiting on `readiness` for what it needs.
    pub fn new(
        entry: &MatrixEntry,
        readiness: Arc<dyn Readiness>,
        base_path: BasePath,
    ) -> Self {
        let on = entry
            .needs
            .iter()
            .filter(|(_, flag)| **flag == Flag::On)
            .map(|(name, _)| name.clone())
            .collect();
        let planned = entry
            .tasks
            .iter()
            .map(|(key, task)| {
                let planned = Planned {
                    seconds: f64::from(task.seconds.0),
                    overlay: task.env.clone(),
                };
                (key.clone(), planned)
            })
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
        let cut = needs
            .0
            .iter()
            .map(|(task, wanted)| {
                let wanted = wanted.iter().filter(|cap| self.on.contains(cap));
                (task.clone(), wanted.cloned().collect())
            })
            .collect();
        self.needs.set(TaskNeeds(cut)).ok();
    }

    /// The planned seconds of a task: zero when the entry doesn't list it.
    fn seconds(&self, key: &TaskKey) -> f64 {
        self.planned.get(key).map_or(0.0, |planned| planned.seconds)
    }

    /// The exports a task's gate collected.
    fn exported(&self, key: &TaskKey) -> Exports {
        let held = self
            .exports
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        held.get(key).cloned().unwrap_or_default()
    }

    /// The `PATH` with the exported directories in front, when any were exported.
    fn path(&self, exports: &Exports) -> Option<(String, String)> {
        if exports.path.is_empty() {
            return None;
        }
        let first = exports.path.iter().map(|dir| dir.display().to_string());
        let rest = self.base_path.0.iter().map(ToString::to_string);
        let joined: Vec<String> = first.chain(rest).collect();
        let name = VarName::from("PATH").to_string();
        Some((name, joined.join(PATH_SEPARATOR)))
    }
}

/// What separates directories in `PATH`.
#[cfg(windows)]
const PATH_SEPARATOR: &str = ";";

/// What separates directories in `PATH`.
#[cfg(not(windows))]
const PATH_SEPARATOR: &str = ":";

impl Scheduler for ShortestFirst {
    fn priority(&self, task: &TaskId<'_>) -> f64 {
        self.seconds(&TaskKey::from(task))
    }

    fn env(&self, task: &TaskId<'_>) -> Vec<(String, String)> {
        let key = TaskKey::from(task);
        let exports = self.exported(&key);
        let shard = self.shard_env.iter();
        let overlay = self
            .planned
            .get(&key)
            .into_iter()
            .flat_map(|planned| &planned.overlay);
        let given = exports
            .env
            .iter()
            .map(|(name, value)| (name, value.to_string()));
        shard
            .map(|(name, value)| (name, value.to_string()))
            .chain(given)
            .chain(overlay.map(|(name, value)| (name, value.to_string())))
            .map(|(name, value)| (name.to_string(), value))
            .chain(self.path(&exports))
            .collect()
    }

    fn gate(&self, task: &TaskId<'_>) -> Gate {
        let key = TaskKey::from(task);
        let needs = self.needs.get();
        let wanted = needs
            .and_then(|needs| needs.0.get(&key))
            .cloned()
            .unwrap_or_default();
        if wanted.is_empty() {
            return Gate::Open;
        }
        let waiting = self.readiness.wait(&wanted);
        let exports = self.exports.clone();
        Gate::Wait(Box::pin(async move {
            let ready = waiting
                .await
                .map_err(|failed| GateFailure(failed.to_string()))?;
            exports
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(key, ready);
            Ok(())
        }))
    }
}

#[cfg(test)]
mod tests;

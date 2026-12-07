//! The shared store of what each task's setups exported, written by the gate
//! future and read for the environment.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use turboshard_plan::TaskKey;

use crate::scheduler::SetupExports;

/// The setup exports of each task, recorded once the task's gate opened.
#[derive(Debug, Default)]
pub(super) struct ExportStore(Mutex<BTreeMap<TaskKey, SetupExports>>);

impl ExportStore {
    /// Locks the exports map, even when an earlier holder of the lock panicked.
    fn lock_exports(&self) -> MutexGuard<'_, BTreeMap<TaskKey, SetupExports>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns the exports that a task's gate collected, or empty exports when
    /// it has none.
    pub(super) fn get_exports(&self, key: &TaskKey) -> SetupExports {
        self.lock_exports().get(key).cloned().unwrap_or_default()
    }

    /// Records what a task's setups exported.
    pub(super) fn insert_exports(&self, key: TaskKey, exports: SetupExports) {
        self.lock_exports().insert(key, exports);
    }
}

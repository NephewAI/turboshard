//! What each task's setups exported, shared with its gate future.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use turboshard_plan::TaskKey;

use crate::readiness::Exports;

/// What each task's setups exported, once its gate opened.
#[derive(Debug, Default)]
pub(super) struct ExportStore(Mutex<BTreeMap<TaskKey, Exports>>);

impl ExportStore {
    /// The map, even when a holder panicked.
    fn lock_exports(&self) -> MutexGuard<'_, BTreeMap<TaskKey, Exports>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The exports a task's gate collected.
    pub(super) fn get(&self, key: &TaskKey) -> Exports {
        self.lock_exports().get(key).cloned().unwrap_or_default()
    }

    /// Records what a task's setups exported.
    pub(super) fn insert(&self, key: TaskKey, exports: Exports) {
        self.lock_exports().insert(key, exports);
    }
}

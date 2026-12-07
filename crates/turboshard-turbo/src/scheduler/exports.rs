//! What each task's setups exported, shared with its gate future.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use turboshard_plan::TaskKey;

use crate::scheduler::SetupExports;

/// What each task's setups exported, once its gate opened.
#[derive(Debug, Default)]
pub(super) struct ExportStore(Mutex<BTreeMap<TaskKey, SetupExports>>);

impl ExportStore {
    /// The exports map, locked even when a holder panicked.
    fn lock_exports(&self) -> MutexGuard<'_, BTreeMap<TaskKey, SetupExports>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The exports a task's gate collected.
    pub(super) fn get_exports(&self, key: &TaskKey) -> SetupExports {
        self.lock_exports().get(key).cloned().unwrap_or_default()
    }

    /// Records what a task's setups exported.
    pub(super) fn insert_exports(&self, key: TaskKey, exports: SetupExports) {
        self.lock_exports().insert(key, exports);
    }
}

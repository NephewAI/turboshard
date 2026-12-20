//! The stored traces that could stand for one task.

use turboshard_plan::{TaskKey, TurboTask};

use super::format::Trace;
use super::key::{TaskBasis, WeakKey};

/// # Task Candidates
///
/// The stored traces of one task that were recorded under the same weak key,
/// newest first.
pub(super) struct TaskCandidates<'t>(pub(super) Vec<&'t Trace>);

impl<'t> TaskCandidates<'t> {
    /// Lists the traces of `all` that are of the task `key` and its weak key.
    pub(super) fn list_candidates(
        key: &TaskKey,
        task: &TurboTask,
        all: &'t [Trace],
    ) -> Self {
        let weak = task.parts.as_ref().map(|parts| {
            WeakKey::derive_weak_key(&TaskBasis {
                definition: parts.definition.clone(),
            })
        });
        Self(
            all.iter()
                .filter(|trace| {
                    trace.identity.task == *key
                        && weak.is_some()
                        && trace.identity.weak_key == weak
                })
                .collect(),
        )
    }

    /// Picks the newest candidate that was recorded at the task's hash.
    pub(super) fn pick_recorded_at(&self, task: &TurboTask) -> Option<Trace> {
        self.0
            .iter()
            .find(|trace| {
                trace.identity.task_hash.is_some()
                    && trace.identity.task_hash == task.hash
            })
            .map(|trace| (*trace).clone())
    }
}

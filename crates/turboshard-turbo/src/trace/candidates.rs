//! The stored traces that could stand for one task.

use turboshard_plan::TurboTask;

use super::stored::StoredTrace;

/// # Task Candidates
///
/// The stored traces of one task that were recorded under the same weak key,
/// newest first.
pub(super) struct TaskCandidates<'t>(pub(super) &'t [StoredTrace]);

impl TaskCandidates<'_> {
    /// Picks the newest candidate that was recorded at the task's hash.
    pub(super) fn pick_recorded_at(
        &self,
        task: &TurboTask,
    ) -> Option<StoredTrace> {
        self.0
            .iter()
            .find(|trace| {
                trace.identity().task_hash.is_some()
                    && trace.identity().task_hash == task.hash
            })
            .cloned()
    }
}

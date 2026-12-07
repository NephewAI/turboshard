//! Finds the first task whose hash in the run summary differs from the plan's
//! hash.

use std::collections::BTreeMap;

use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

use crate::shard::RunSummary;

/// # Plan Hash Mismatch
///
/// The first task, by id, whose hash in the shard differs from the hash in the
/// plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashMismatch {
    /// The task whose hashes differ.
    pub task: TaskKey,
    /// The hash that the plan holds for the task.
    pub plan: TaskHash,
    /// The hash that turbo computed for the task in this shard.
    pub turbo: TaskHash,
}

impl HashMismatch {
    /// Finds the first task of the summary, by id, whose hash differs from the
    /// entry's.
    pub(super) fn find_in_summary(
        entry: &MatrixEntry,
        summary: &RunSummary,
    ) -> Option<Self> {
        let planned: BTreeMap<&TaskKey, &TaskHash> = entry
            .tasks
            .iter()
            .filter_map(|task| Some((&task.id, task.hash.as_ref()?)))
            .collect();
        summary
            .tasks
            .iter()
            .filter_map(|task| {
                let plan = planned.get(&task.task_id)?;
                let turbo = task.hash.as_ref()?;
                (turbo != *plan).then(|| Self {
                    task: task.task_id.clone(),
                    plan: (*plan).clone(),
                    turbo: turbo.clone(),
                })
            })
            .min_by(|first, second| first.task.cmp(&second.task))
    }
}

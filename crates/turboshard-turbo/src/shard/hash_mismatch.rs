//! The first task whose hash is not the plan's.

use std::collections::BTreeMap;

use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

use crate::summary::RunSummary;

/// The first task, by id, whose hash differs from the plan's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashMismatch {
    /// The task.
    pub task: TaskKey,
    /// The plan's hash.
    pub plan: TaskHash,
    /// Turbo's hash in this shard.
    pub turbo: TaskHash,
}

impl HashMismatch {
    /// The first task of the summary whose hash differs from the entry's.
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

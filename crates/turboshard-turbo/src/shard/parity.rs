//! Whether the shard's hashes are the plan's.

use std::collections::BTreeMap;

use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

use crate::summary::RunSummary;

/// Whether the shard's hashes are the plan's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HashParity {
    /// Every hash the entry holds matched.
    Matched,
    /// The entry holds no hashes, so there was nothing to check.
    Skipped,
    /// The first task, by id, whose hash differs.
    Mismatch {
        /// The task.
        task: TaskKey,
        /// The plan's hash.
        plan: TaskHash,
        /// Turbo's hash in this shard.
        turbo: TaskHash,
    },
}

impl HashParity {
    /// Checks each hash against the entry's; no hashes skips the check.
    pub(super) fn check_summary_hashes(
        entry: &MatrixEntry,
        summary: &RunSummary,
    ) -> Self {
        let planned: BTreeMap<&TaskKey, &TaskHash> = entry
            .tasks
            .iter()
            .filter_map(|(key, task)| Some((key, task.hash.as_ref()?)))
            .collect();
        if planned.is_empty() {
            return Self::Skipped;
        }
        let mut tasks: Vec<_> = summary.tasks.iter().collect();
        tasks.sort_by(|a, b| a.task_id.cmp(&b.task_id));
        let differing = tasks.into_iter().find_map(|task| {
            let plan = planned.get(&task.task_id)?;
            let turbo = task.hash.as_ref()?;
            (turbo != *plan).then(|| Self::Mismatch {
                task: task.task_id.clone(),
                plan: (*plan).clone(),
                turbo: turbo.clone(),
            })
        });
        differing.unwrap_or(Self::Matched)
    }
}

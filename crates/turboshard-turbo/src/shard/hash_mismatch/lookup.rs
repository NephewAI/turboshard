//! The plan's hashes and the shard's summary tasks, side by side.

use std::collections::BTreeMap;

use turboshard_plan::{MatrixEntry, TaskHash, TaskKey};

use super::changes::DependencyChange;
use crate::shard::{RunSummary, SummaryTask};

/// The plan's hashes and the shard's summary tasks, by task id.
pub(super) struct HashLookup<'a> {
    /// The plan's hash of each task that the entry runs or depends on.
    planned: BTreeMap<&'a TaskKey, &'a TaskHash>,
    /// The shard's summary task for each task of the run.
    summarized: BTreeMap<&'a TaskKey, &'a SummaryTask>,
}

impl<'a> HashLookup<'a> {
    /// Indexes the entry's planned hashes and the summary's tasks.
    pub(super) fn new(entry: &'a MatrixEntry, summary: &'a RunSummary) -> Self {
        let own = entry
            .tasks
            .iter()
            .filter_map(|task| Some((&task.id, task.hash.as_ref()?)));
        Self {
            planned: own.chain(&entry.dependencies).collect(),
            summarized: summary
                .tasks
                .iter()
                .map(|task| (&task.task_id, task))
                .collect(),
        }
    }

    /// Returns the shard's summary of a task, when the run has it.
    pub(super) fn find_summary(&self, id: &TaskKey) -> Option<&'a SummaryTask> {
        self.summarized.get(id).copied()
    }

    /// Lists the dependencies of `shard` whose hash differs from the plan's.
    pub(super) fn list_dependency_changes(
        &self,
        shard: &SummaryTask,
    ) -> Vec<DependencyChange> {
        let hashes = shard.hashing.dependencies.iter().filter_map(|id| {
            let turbo = self.find_summary(id)?.hash.as_ref()?;
            Some((id, self.planned.get(id)?, turbo))
        });
        hashes
            .filter_map(|(id, plan, turbo)| {
                DependencyChange::compare_hashes(id, plan, turbo)
            })
            .collect()
    }
}

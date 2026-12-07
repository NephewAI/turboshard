//! Helpers that read a plan the way the property tests need.

use std::collections::BTreeSet;

use crate::names::JobGroup;
use crate::shards::plan::{PlannedTask, ShardPlan};
use crate::shards::runner::RunnerShard;
use crate::tasks::explanation::{PlanStep, TaskExplanation};
use crate::tasks::input::TaskKey;

impl ShardPlan {
    /// Returns the ids of the planned tasks.
    pub(in super::super) fn kept_ids(&self) -> BTreeSet<&TaskKey> {
        self.tasks.iter().map(|task| &task.id).collect()
    }

    /// Returns the ids of the tasks that the shards list as planned.
    pub(in super::super) fn placed_ids(&self) -> Vec<&TaskKey> {
        self.shards
            .iter()
            .flat_map(|shard| &shard.planned)
            .collect()
    }

    /// Returns the planned tasks of the plan, by id.
    pub(in super::super) fn planned_tasks(
        &self,
        id: &TaskKey,
    ) -> Option<&PlannedTask> {
        self.tasks.iter().find(|task| task.id == *id)
    }

    /// Returns the shards of a group.
    pub(in super::super) fn group_shards(
        &self,
        group: &JobGroup,
    ) -> Vec<&RunnerShard> {
        self.shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .collect()
    }

    /// Returns whether a shard's matrix entry lists a hash.
    pub(in super::super) fn lists_hashes(shards: &[&RunnerShard]) -> bool {
        let tasks = shards.iter().flat_map(|shard| shard.entry.tasks.iter());
        tasks.into_iter().any(|task| task.hash.is_some())
    }

    /// Returns the ids of the tasks that the left shards plan.
    pub(in super::super) fn rescued_ids(&self) -> BTreeSet<&TaskKey> {
        self.left.iter().flat_map(|shard| &shard.planned).collect()
    }
}

impl TaskExplanation {
    /// Returns the text of the reason at a step, or empty text when there is
    /// none.
    pub(in super::super) fn reason_text(&self, step: PlanStep) -> &str {
        let found = self.reasons.iter().find(|reason| reason.step == step);
        found.map_or("", |reason| reason.text.0.as_str())
    }
}

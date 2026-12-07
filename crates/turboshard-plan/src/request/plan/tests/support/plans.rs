//! Reading a plan the way the properties need.

use std::collections::BTreeSet;

use crate::names::JobGroup;
use crate::shards::plan::{PlannedTask, ShardPlan};
use crate::shards::runner::RunnerShard;
use crate::tasks::explanation::{PlanStep, TaskExplanation};
use crate::tasks::input::TaskKey;

impl ShardPlan {
    /// The ids of the planned tasks.
    pub(in super::super) fn kept_ids(&self) -> BTreeSet<&TaskKey> {
        self.tasks.iter().map(|task| &task.id).collect()
    }

    /// The ids of the tasks the shards list as planned.
    pub(in super::super) fn placed_ids(&self) -> Vec<&TaskKey> {
        self.shards
            .iter()
            .flat_map(|shard| &shard.planned)
            .collect()
    }

    /// The planned tasks in the plan, by id.
    pub(in super::super) fn planned_tasks(
        &self,
        id: &TaskKey,
    ) -> Option<&PlannedTask> {
        self.tasks.iter().find(|task| task.id == *id)
    }

    /// The shards of a group.
    pub(in super::super) fn group_shards(
        &self,
        group: &JobGroup,
    ) -> Vec<&RunnerShard> {
        self.shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .collect()
    }

    /// Whether a shard's matrix entry lists a hash.
    pub(in super::super) fn lists_hashes(shards: &[&RunnerShard]) -> bool {
        let tasks = shards.iter().flat_map(|shard| shard.entry.tasks.iter());
        tasks.into_iter().any(|task| task.hash.is_some())
    }

    /// The ids of the tasks the left shards plan.
    pub(in super::super) fn rescued_ids(&self) -> BTreeSet<&TaskKey> {
        self.left.iter().flat_map(|shard| &shard.planned).collect()
    }
}

impl TaskExplanation {
    /// The text of the reason at a step, empty when it has none.
    pub(in super::super) fn reason_text(&self, step: PlanStep) -> &str {
        let found = self.reasons.iter().find(|reason| reason.step == step);
        found.map_or("", |reason| reason.text.0.as_str())
    }
}

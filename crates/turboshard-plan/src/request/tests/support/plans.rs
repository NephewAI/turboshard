//! Reading a plan the way the properties need.

use std::collections::BTreeSet;

use crate::explain::{Explanation, Step};
use crate::names::JobGroup;
use crate::plan::{Plan, PlannedTask};
use crate::shard::Shard;
use crate::task::TaskKey;

impl Plan {
    /// The ids of the planned tasks.
    pub(in super::super) fn kept(&self) -> BTreeSet<&TaskKey> {
        self.tasks.iter().map(|task| &task.id).collect()
    }

    /// The ids of the tasks the shards list as planned.
    pub(in super::super) fn placed(&self) -> Vec<&TaskKey> {
        self.shards
            .iter()
            .flat_map(|shard| &shard.planned)
            .collect()
    }

    /// The planned tasks in the plan, by id.
    pub(in super::super) fn planned(
        &self,
        id: &TaskKey,
    ) -> Option<&PlannedTask> {
        self.tasks.iter().find(|task| task.id == *id)
    }

    /// The shards of a group.
    pub(in super::super) fn group(&self, group: &JobGroup) -> Vec<&Shard> {
        self.shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .collect()
    }

    /// Whether a shard's matrix entry lists a hash.
    pub(in super::super) fn lists_hashes(shards: &[&Shard]) -> bool {
        let tasks = shards.iter().flat_map(|shard| shard.entry.tasks.values());
        tasks.into_iter().any(|task| task.hash.is_some())
    }

    /// The ids of the tasks the left shards plan.
    pub(in super::super) fn rescued(&self) -> BTreeSet<&TaskKey> {
        self.left.iter().flat_map(|shard| &shard.planned).collect()
    }
}

impl Explanation {
    /// The text of the reason at a step, empty when it has none.
    pub(in super::super) fn text(&self, step: Step) -> &str {
        let found = self.reasons.iter().find(|reason| reason.step == step);
        found.map_or("", |reason| reason.text.0.as_str())
    }
}

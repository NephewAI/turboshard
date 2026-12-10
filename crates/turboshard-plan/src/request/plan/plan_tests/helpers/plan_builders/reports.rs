//! Helpers that read what a plan, a pool and a weight source report.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::PlanError;
use crate::names::{CapName, JobGroup, PoolName};
use crate::plan_note::PlanNote;
use crate::request::plan::PlanRequest;
use crate::runners::count::RunnerCount;
use crate::shards::matrix::GroupMatrices;
use crate::shards::plan::{MatrixBytes, PlannedTask, ShardPlan};
use crate::shards::runner::RunnerShard;
use crate::tasks::explanation::{PlanStep, TaskExplanation};
use crate::tasks::input::TaskKey;
use crate::tasks::weight::WeightSource;

impl PlanRequest {
    /// Returns whether the pool at a position fits every task, by hosts,
    /// refusals and pins.
    pub(crate) fn pool_fits(
        &self,
        at: usize,
        members: &[&PlannedTask],
    ) -> bool {
        let pool = self.pools.get(at);
        pool.is_some_and(|pool| {
            members.iter().all(|member| {
                let hosts = self.host_needs(member);
                let pins = self.pins_of(&member.id);
                hosts.iter().all(|need| pool.has.contains(need))
                    && member.needs.iter().all(|n| !pool.refuses.contains(n))
                    && pins.iter().all(|pin| self.pool_index(pin) == Some(at))
            })
        })
    }

    /// Returns the host needs among a planned task's needs.
    pub(crate) fn host_needs(&self, task: &PlannedTask) -> BTreeSet<CapName> {
        task.needs
            .iter()
            .filter(|name| self.capabilities.is_host(name))
            .cloned()
            .collect()
    }
}

impl ShardPlan {
    /// Returns the planned tasks of the unit that a task is in.
    pub(crate) fn unit_members(&self, task: &PlannedTask) -> Vec<&PlannedTask> {
        let unit = self.units.get(task.unit.0).into_iter();
        let ids = unit.flat_map(|unit| &unit.tasks);
        ids.filter_map(|id| self.planned_tasks(id)).collect()
    }
}

impl ShardPlan {
    /// Builds one matrix per group and drops the hashes from any matrix over
    /// the limit.
    pub(crate) fn fit_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<GroupMatrices, PlanError> {
        self.fit_matrices(&self.shards, limit, JobGroup::clone)
    }
}

impl WeightSource {
    /// Returns the part of the source that an explanation must name.
    pub(crate) fn describe_origin(&self) -> String {
        match self {
            Self::Cache { hash, .. } => hash.to_string(),
            Self::NameMean { task } => task.to_string(),
            Self::Fallback { rule } => rule.0.to_string(),
            Self::Default => "default-seconds".to_owned(),
        }
    }
}

impl ShardPlan {
    /// Returns whether the plan queued shards on a full fixed fleet.
    pub(crate) fn queues_on(&self, pool: &PoolName) -> bool {
        let at_pool = |note: &PlanNote| match note {
            PlanNote::Queued { pool: on, .. } => on == pool,
            PlanNote::MatrixFull { .. } => false,
        };
        self.notes.iter().any(at_pool)
    }

    /// Returns the shards that the plan sent to a pool.
    pub(crate) fn shards_on(&self, pool: &str) -> RunnerCount {
        let used = self.pools.iter().find(|used| used.name.0 == pool);
        used.map_or_else(RunnerCount::default, |used| used.shards)
    }
}

impl ShardPlan {
    /// Returns the ids of the planned tasks.
    pub(crate) fn kept_ids(&self) -> BTreeSet<&TaskKey> {
        self.tasks.iter().map(|task| &task.id).collect()
    }

    /// Returns the ids of the tasks that the shards list as planned.
    pub(crate) fn placed_ids(&self) -> Vec<&TaskKey> {
        self.shards
            .iter()
            .flat_map(|shard| &shard.planned)
            .collect()
    }

    /// Returns the planned tasks of the plan, by id.
    pub(crate) fn planned_tasks(&self, id: &TaskKey) -> Option<&PlannedTask> {
        self.tasks.iter().find(|task| task.id == *id)
    }

    /// Returns the shards of a group.
    pub(crate) fn group_shards(&self, group: &JobGroup) -> Vec<&RunnerShard> {
        self.shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .collect()
    }

    /// Returns whether a shard's matrix entry lists a hash.
    pub(crate) fn lists_hashes(shards: &[&RunnerShard]) -> bool {
        let tasks = shards.iter().flat_map(|shard| shard.entry.tasks.iter());
        tasks.into_iter().any(|task| task.hash.is_some())
    }

    /// Returns the ids of the tasks that the left shards plan.
    pub(crate) fn rescued_ids(&self) -> BTreeSet<&TaskKey> {
        self.left.iter().flat_map(|shard| &shard.planned).collect()
    }
}

impl TaskExplanation {
    /// Returns the text of the reason at a step, or empty text when there is
    /// none.
    pub(crate) fn reason_text(&self, step: PlanStep) -> &str {
        let found = self.reasons.iter().find(|reason| reason.step == step);
        found.map_or("", |reason| reason.text.0.as_str())
    }
}

impl ShardPlan {
    /// Maps each task an entry lists to its rank in whole seconds.
    pub(crate) fn rank_seconds(&self) -> BTreeMap<&TaskKey, u64> {
        let listed = self.shards.iter().flat_map(|s| &s.entry.tasks);
        listed.map(|task| (&task.id, task.rank.as_secs())).collect()
    }
}

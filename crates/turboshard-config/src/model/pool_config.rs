//! A pool of runners.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    CapName, FleetKind, JobGroup, OnFull, PoolName, PoolPriority, RunnerCost,
    RunnerPool, RunsOn, ShardProfile,
};

use crate::runner_capacity::RunnerCapacity;

/// A pool of runners.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PoolConfig {
    /// A label, labels, a runner group, or a template.
    pub runs_on: RunsOn,
    /// The key of this pool's matrix in the matrices output.
    #[serde(default = "PoolConfig::default_group")]
    pub group: JobGroup,
    /// Capabilities the pool has: hosts, or setups it already provides.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// Setup capabilities it never takes.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub refuses: Vec<CapName>,
    /// A fixed fleet's probe; none means no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<RunnerCapacity>,
    /// What a class does when its only pools are full fixed fleets.
    #[serde(default)]
    pub on_full: OnFull,
    /// Higher fills first.
    #[serde(default)]
    pub priority: PoolPriority,
    /// Relative cost per runner-minute; breaks priority ties.
    #[serde(default)]
    pub cost: RunnerCost,
    /// The size and speed of one runner.
    #[serde(default)]
    pub shard: ShardProfile,
}

impl PoolConfig {
    /// The job group of a pool that names none.
    #[must_use]
    pub fn default_group() -> JobGroup {
        JobGroup::from("default")
    }

    /// The pool as the planner sees it, under the name the config gives it.
    pub(crate) fn build_runner_pool(&self, name: &PoolName) -> RunnerPool {
        RunnerPool {
            name: name.clone(),
            group: self.group.clone(),
            runs_on: self.runs_on.clone(),
            has: self.has.clone(),
            refuses: self.refuses.clone(),
            fleet: if self.capacity.is_some() {
                FleetKind::Fixed
            } else {
                FleetKind::Unlimited
            },
            on_full: self.on_full,
            priority: self.priority,
            cost: self.cost,
            shard: self.shard,
        }
    }
}

#[cfg(test)]
mod tests;

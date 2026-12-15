//! The definition of one runner pool as the config file writes it.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{
    CapName, FleetKind, JobGroup, OnFull, PoolCheckout, PoolName, PoolPriority,
    RunnerCost, RunnerPool, RunsOn, ShardProfile,
};

use crate::model::capacity::RunnerCapacity;

/// # Runner Pool Definition
///
/// One pool of runners that shards can run on, with its labels, capabilities,
/// capacity and cost.
#[derive(
    Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PoolConfig {
    /// What the workflow's `runs-on` receives: a label, a list of labels, a
    /// runner group, or a template.
    pub runs_on: RunsOn,
    /// The key of this pool's matrix in the matrices output; defaults to
    /// `default`.
    #[serde(default = "PoolConfig::default_group")]
    pub group: JobGroup,
    /// The capabilities the pool already provides, such as hosted services or
    /// setups that its runners have done.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// The setup capabilities that this pool never takes on.
    #[serde(default)]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub refuses: Vec<CapName>,
    /// The probe that counts a fixed fleet's free runners; `None` means the
    /// pool has no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<RunnerCapacity>,
    /// What a task class does when every pool it can use is a full fixed fleet.
    #[serde(default)]
    pub on_full: OnFull,
    /// The fill priority, where a higher value fills first.
    #[serde(default)]
    pub priority: PoolPriority,
    /// The relative cost of one runner-minute, which breaks ties in priority.
    #[serde(default)]
    pub cost: RunnerCost,
    /// The size of one runner in this pool.
    #[serde(default)]
    pub shard: ShardProfile,
    /// Whether the pool's shards check out only what their tasks read, when
    /// `sparse-checkout` is on, or the whole repository; `full` suits
    /// persistent runners, which a sparse checkout would leave to start over.
    #[serde(default)]
    pub checkout: PoolCheckout,
}

impl PoolConfig {
    /// Returns the job group of a pool that names none.
    fn default_group() -> JobGroup {
        JobGroup::from("default")
    }

    /// Builds the planner's view of the pool under the name the config gives
    /// it.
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
            checkout: self.checkout,
        }
    }
}

#[cfg(test)]
mod pool_tests;

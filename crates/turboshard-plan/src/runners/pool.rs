//! The [`RunnerPool`] type and its ordering, fleet kind, priority and cost
//! fields.

mod checkout;
mod runs_on;

use std::cmp::Ordering;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{CapName, JobGroup, PoolName};
use crate::runners::profile::ShardProfile;

pub use checkout::PoolCheckout;
pub use runs_on::{RenderedRunsOn, RunsOn};

/// # Full Fleet Behavior
///
/// What the plan does when a fixed fleet has no free runner. It is the pool's
/// `on-full` key.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum OnFull {
    /// Send the shards anyway, each to the pool that would start it soonest:
    /// the jobs that wait there, over the online runners, times `time-factor`.
    #[default]
    Queue,
    /// Stop the plan with an error.
    Fail,
}

/// # Pool Priority
///
/// The priority of a pool. A pool with a higher priority fills first. The
/// default is zero.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct PoolPriority(#[generator(-2..=2i32)] pub i32);

/// # Runner Cost
///
/// The relative cost of one runner-minute in a pool. It breaks ties between
/// pools of equal priority, and the default is 1.0. A cost of 0 marks a free
/// pool, which a wall target fills first.
///
/// # Examples
///
/// ```
/// use turboshard_plan::RunnerCost;
///
/// assert_eq!(RunnerCost::default(), RunnerCost(1.0));
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RunnerCost(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..=4)
            .map_gen(|n| f64::from(n) / 2.0)
    )]
    pub f64,
);

impl RunnerCost {
    /// Returns whether a runner-minute costs nothing, as on a pool of
    /// self-hosted boxes.
    #[must_use]
    pub fn is_free(self) -> bool {
        self.0 <= 0.0
    }
}

impl Default for RunnerCost {
    fn default() -> Self {
        Self(1.0)
    }
}

/// # Fleet Kind
///
/// Whether a pool has a limit on how many shards it can take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum FleetKind {
    /// A hosted or autoscaled pool, such as `StarSling`, `RunsOn` or
    /// GitHub-hosted, takes every shard sent to it.
    Unlimited,
    /// A fixed set of runners that every run shares, where only the free
    /// runners can take shards.
    Fixed,
}

/// # Runner Pool Definition
///
/// A pool of interchangeable runners behind one `runs-on`, as the planner sees
/// it. It comes from one entry of the profile's `pools` in the config.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct RunnerPool {
    /// The pool's key in the config.
    pub name: PoolName,
    /// The job group whose matrix receives the pool's shards.
    pub group: JobGroup,
    /// Where the pool's shards run.
    pub runs_on: RunsOn,
    /// The capabilities that the pool has, either as host capabilities or as
    /// setups it already provides.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// The setup capabilities that the pool never takes, so tasks that need
    /// them go elsewhere.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub refuses: Vec<CapName>,
    /// Whether the pool has a limit on its runners.
    pub fleet: FleetKind,
    /// What happens when a fixed fleet has no free runner.
    pub on_full: OnFull,
    /// The pool's priority, where a higher value fills first.
    pub priority: PoolPriority,
    /// The relative cost of one runner-minute in the pool.
    pub cost: RunnerCost,
    /// The size of one of the pool's runners.
    pub shard: ShardProfile,
    /// How much of the repository the pool's shards check out.
    pub checkout: PoolCheckout,
}

impl RunnerPool {
    /// Lists the job groups of the pools, in order of first appearance.
    pub(crate) fn list_job_groups(pools: &[Self]) -> Vec<JobGroup> {
        let first = |at: &usize, pool: &Self| {
            pools.iter().position(|other| other.group == pool.group)
                == Some(*at)
        };
        let firsts = pools.iter().enumerate();
        let firsts = firsts.filter(|(at, pool)| first(at, pool));
        firsts.map(|(_, pool)| pool.group.clone()).collect()
    }

    /// # Pool Precedence Order
    ///
    /// Orders pools by priority descending, then by cost ascending. The better
    /// pool sorts first.
    #[must_use]
    pub fn compare_precedence(&self, other: &Self) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| self.cost.0.total_cmp(&other.cost.0))
    }
}

#[cfg(test)]
mod pool_tests;

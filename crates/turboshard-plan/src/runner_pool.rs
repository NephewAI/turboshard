//! Pools as the planner sees them.

mod runs_on;

use std::cmp::Ordering;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{CapName, JobGroup, PoolName};
use crate::shard_profile::ShardProfile;

pub use runs_on::{RenderedRunsOn, RunsOn, RunsOnGroup};

/// Where a shard waits when its pool's fleet has nothing free.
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
    /// Send the shards anyway; they wait for a runner.
    #[default]
    Queue,
    /// Stop the plan.
    Fail,
}

/// Higher priority fills first.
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

/// Relative cost per runner-minute; breaks priority ties.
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

impl Default for RunnerCost {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Whether a pool has a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum FleetKind {
    /// `StarSling`, `RunsOn` or GitHub-hosted: takes every shard sent to it.
    Unlimited,
    /// Runners every run shares; only the free ones can take shards.
    Fixed,
}

/// A pool of interchangeable runners behind one `runs-on`.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct RunnerPool {
    /// The pool's key in the config.
    pub name: PoolName,
    /// The job group whose matrix its shards go in.
    pub group: JobGroup,
    /// Where its shards run.
    pub runs_on: RunsOn,
    /// Capabilities the pool has: hosts, or setups it already provides.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// Setup capabilities it never takes.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub refuses: Vec<CapName>,
    /// Whether it has a limit.
    pub fleet: FleetKind,
    /// What happens when a fixed fleet has nothing free.
    pub on_full: OnFull,
    /// Higher fills first.
    pub priority: PoolPriority,
    /// Cost per runner-minute.
    pub cost: RunnerCost,
    /// The size and speed of one of its runners.
    pub shard: ShardProfile,
}

impl RunnerPool {
    /// Orders pools: priority descending, then cost ascending.
    #[must_use]
    pub fn compare_precedence(&self, other: &Self) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| self.cost.0.total_cmp(&other.cost.0))
    }
}

#[cfg(test)]
mod tests;

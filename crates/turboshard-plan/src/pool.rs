//! Pools as the planner sees them.

use std::cmp::Ordering;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::{CapName, JobGroup, Label, PoolName, Rendered};
use crate::profile::ShardProfile;
use crate::template::Template;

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
pub struct Priority(#[generator(-2..=2i32)] pub i32);

/// Relative cost per runner-minute; breaks priority ties.
///
/// # Examples
///
/// ```
/// use turboshard_plan::Cost;
///
/// assert_eq!(Cost::default(), Cost(1.0));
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
pub struct Cost(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..=4)
            .map_gen(|n| f64::from(n) / 2.0)
    )]
    pub f64,
);

impl Default for Cost {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Whether a pool has a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Fleet {
    /// `StarSling`, `RunsOn` or GitHub-hosted: takes every shard sent to it.
    Unlimited,
    /// Runners every run shares; only the free ones can take shards.
    Fixed,
}

/// The `runs-on` of a pool: a label, labels, or a runner group.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(untagged)]
pub enum RunsOn {
    /// One label, or a template filled per shard.
    Label(Template),
    /// Several labels.
    Labels(#[generator(produce::<Vec<_>>().with().len(0usize..=2))] Vec<Label>),
    /// A runner group and labels within it.
    Group {
        /// The group's name.
        group: Label,
        /// Labels a runner in the group carries.
        #[serde(default)]
        #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
        labels: Vec<Label>,
    },
}

/// A `runs-on` ready for a matrix entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RenderedRunsOn {
    /// One label.
    Label(Rendered),
    /// Several labels.
    Labels(Vec<Label>),
    /// A runner group and labels.
    Group {
        /// The group's name.
        group: Label,
        /// The labels.
        labels: Vec<Label>,
    },
}

/// A pool of interchangeable runners behind one `runs-on`.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct Pool {
    /// The pool's key in the config.
    pub name: PoolName,
    /// The job group whose matrix its shards go in.
    pub group: JobGroup,
    /// Where its shards run.
    pub runs_on: RunsOn,
    /// Host capabilities the pool has.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub has: Vec<CapName>,
    /// Setup capabilities it never takes.
    #[generator(produce::<Vec<_>>().with().len(0usize..=1))]
    pub refuses: Vec<CapName>,
    /// Whether it has a limit.
    pub fleet: Fleet,
    /// What happens when a fixed fleet has nothing free.
    pub on_full: OnFull,
    /// Higher fills first.
    pub priority: Priority,
    /// Cost per runner-minute.
    pub cost: Cost,
    /// The size and speed of one of its runners.
    pub shard: ShardProfile,
}

impl Pool {
    /// Orders pools: priority descending, then cost ascending.
    #[must_use]
    pub fn precedence(&self, other: &Self) -> Ordering {
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| self.cost.0.total_cmp(&other.cost.0))
    }
}

#[cfg(test)]
mod tests;

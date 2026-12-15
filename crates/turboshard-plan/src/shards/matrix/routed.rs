//! The routed shard: what a workflow's matrix holds for one shard.

use std::collections::BTreeMap;
use std::fmt;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::{CapFlag, MatrixEntry};
use crate::names::{CapName, JobGroup, PoolName, ShardName};
use crate::runners::pool::RenderedRunsOn;
use crate::shards::context::{RunAttempt, ShardIndex};

/// # Shard List
///
/// The list of the stored plan that a shard comes from.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum ShardList {
    /// The plan's own shards, which the `matrices` output routes.
    #[default]
    Shards,
    /// The shards to run if the other run fails, which `left` routes.
    Left,
}

/// # Plan Store
///
/// Where the plan job stored the plan, which every shard job reads it from.
/// It prints as the cache's name in error messages.
///
/// # Examples
///
/// ```
/// use turboshard_plan::PlanStore;
///
/// assert_eq!(PlanStore::Turbo.to_string(), "the turbo remote cache");
/// assert_eq!(PlanStore::Actions.to_string(), "the GitHub Actions cache");
/// ```
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(rename_all = "lowercase")]
pub enum PlanStore {
    /// The turbo remote cache, when the run has credentials for one.
    Turbo,
    /// The GitHub Actions cache, which every run has.
    Actions,
}

impl fmt::Display for PlanStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Turbo => "the turbo remote cache",
            Self::Actions => "the GitHub Actions cache",
        })
    }
}

/// # Plan Step
///
/// The step of a workflow that stores a plan, as the runner names it. A run
/// can have several, each storing a plan of its own, and the same step of
/// another run stores the plan that stands for it there.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct PlanStep {
    /// The id of the job that runs the step, from `GITHUB_JOB`.
    pub job: String,
    /// The step's identity within its job, from `GITHUB_ACTION`: its `id`, or
    /// the runner's numbered name when it has none.
    pub action: String,
}

/// # Plan Location
///
/// Where a run's stored plan is: the cache that holds it, the step that wrote
/// it and the run attempt of that step.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct PlanLocation {
    /// The attempt of the run whose plan job stored the plan.
    pub attempt: RunAttempt,
    /// The step that stored the plan.
    pub step: PlanStep,
    /// The cache that holds the plan.
    pub store: PlanStore,
}

/// # Routed Shard
///
/// What a workflow's matrix holds for one shard: enough for GitHub to start
/// and route the job, and for the shard to find its full [`MatrixEntry`] in the
/// stored plan. Its size does not depend on the number of tasks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutedShard {
    /// The shard's display name, such as `linux 3/33 · trx`.
    pub name: ShardName,
    /// The job group that the matrix is named for; for a `left` shard it is
    /// `left-` and the entry's group.
    pub group: JobGroup,
    /// The position of the shard in its group, counting from 1.
    pub index: ShardIndex,
    /// The pool that the shard runs on.
    pub pool: PoolName,
    /// The job's `runs-on`, rendered for this shard.
    #[serde(rename = "runs-on")]
    pub runs_on: RenderedRunsOn,
    /// One flag per setup capability, which says whether the shard needs it.
    pub needs: BTreeMap<CapName, CapFlag>,
    /// One flag per capability that the pool has.
    pub has: BTreeMap<CapName, CapFlag>,
    /// The stored plan that holds the shard's entry. Its attempt stays the
    /// same when a later attempt re-runs only the shard jobs.
    pub plan: PlanLocation,
    /// The list of the stored plan that holds the shard's entry.
    #[serde(default)]
    pub list: ShardList,
}

impl MatrixEntry {
    /// # Route Matrix Entry
    ///
    /// Returns the routed shard that stands for this entry in a matrix. The
    /// group is the matrix's name, which differs from the entry's for `left`.
    #[must_use]
    pub fn route(
        &self,
        group: JobGroup,
        list: ShardList,
        at: &PlanLocation,
    ) -> RoutedShard {
        RoutedShard {
            name: self.name.clone(),
            group,
            index: self.index,
            pool: self.pool.clone(),
            runs_on: self.runs_on.clone(),
            needs: self.needs.clone(),
            has: self.has.clone(),
            plan: at.clone(),
            list,
        }
    }
}

impl RoutedShard {
    /// # Is Routed Entry
    ///
    /// Returns whether the entry is the one this shard stands for: the same
    /// position in the same group, as the matrix names it.
    #[must_use]
    pub fn is_routing(&self, entry: &MatrixEntry) -> bool {
        let group = match self.list {
            ShardList::Shards => entry.group.clone(),
            ShardList::Left => JobGroup(format!("left-{}", entry.group)),
        };
        self.group == group && self.index == entry.index
    }
}

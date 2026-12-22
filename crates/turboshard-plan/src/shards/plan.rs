//! The [`ShardPlan`] type: what the planner decided, ready for the matrices and
//! `plan.json`.

mod fit;
mod outputs_error;
mod planned;
mod summary;

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::names::{JobGroup, TaskHash};
use crate::plan_note::PlanNote;
use crate::request::cache::CacheState;
use crate::shards::matrix::{
    GroupMatrices, MatrixEntry, PlanLocation, ShardList,
};
use crate::shards::runner::RunnerShard;
use crate::shards::unit::ShardUnit;
use crate::tasks::explanation::TaskExplanation;
use crate::tasks::input::TaskKey;

pub use fit::{OutputBytes, RoutedOutputs};
pub use outputs_error::OutputsError;
pub use planned::{PlannedTask, ShardRef, TracedTask};
pub use summary::{GroupSummary, PoolUse, ReportCount, SkippedTasks};

/// # Shard Plan
///
/// The planner's output for one request: the planned tasks, the units, the
/// shards and a summary of what the plan left out. The binary writes it as
/// `plan.json` and derives the matrices from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShardPlan {
    /// How much each pool was used.
    pub pools: Vec<PoolUse>,
    /// The totals of each job group, in config order.
    pub groups: IndexMap<JobGroup, GroupSummary>,
    /// The planned tasks, sorted by id.
    pub tasks: Vec<PlannedTask>,
    /// The tasks that the plan left out.
    pub skipped: SkippedTasks,
    /// The tasks a recorded trace vouches for: left out when `traces.skip` is
    /// `on`, still planned when it is `shadow`.
    pub traced: Vec<TracedTask>,
    /// The hash of every task in the graph, whether it hit the cache or missed.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The units that hold the planned tasks.
    pub units: Vec<ShardUnit>,
    /// The shards, ordered by group and then by position.
    pub shards: Vec<RunnerShard>,
    /// With `defer-to`, the shards to run if the other run fails. Empty means
    /// that no tasks are deferred.
    pub left: Vec<RunnerShard>,
    /// With `defer-to`, the tasks that this plan leaves to the other run.
    pub deferred: Vec<TaskKey>,
    /// The warnings that the plan carries.
    pub notes: Vec<PlanNote>,
    /// The reasons for the tasks that the `explain` input named.
    pub explanations: Vec<TaskExplanation>,
}

/// # Left Output
///
/// Whether the plan writes the `left` output, which holds the shards to run if
/// the run it defers to fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOutput {
    /// The plan writes `left`.
    Written,
    /// The plan writes no `left`.
    Omitted,
}

impl ShardPlan {
    /// # List Missed Tasks
    ///
    /// Returns the planned tasks whose result isn't known to be in the remote
    /// cache, in the order of the plan.
    pub fn list_missed_tasks(&self) -> impl Iterator<Item = &TaskKey> {
        let missed = |task: &&PlannedTask| task.cache != CacheState::Hit;
        self.tasks.iter().filter(missed).map(|task| &task.id)
    }

    /// # Route Outputs
    ///
    /// Returns the `matrices` output, and `left` when it is written, with one
    /// routed shard per shard of the plan. `at` says where the plan is
    /// stored, and `others` is the size of every other output of the
    /// plan job. It fails when all of them together would pass GitHub's limit.
    pub fn route_outputs(
        &self,
        at: &PlanLocation,
        left: LeftOutput,
        others: OutputBytes,
    ) -> Result<RoutedOutputs, OutputsError> {
        self.check_outputs(at, left, others, OutputBytes::BUDGET)
    }

    /// Routes the outputs and checks their size against `budget`.
    pub(crate) fn check_outputs(
        &self,
        at: &PlanLocation,
        left: LeftOutput,
        others: OutputBytes,
        budget: OutputBytes,
    ) -> Result<RoutedOutputs, OutputsError> {
        let name = |group: &JobGroup| JobGroup(format!("left-{group}"));
        let own = ShardList::Shards;
        let routed = RoutedOutputs {
            matrices: self.route_shards(&self.shards, own, at, JobGroup::clone),
            left: (left == LeftOutput::Written).then(|| {
                self.route_shards(&self.left, ShardList::Left, at, name)
            }),
        };
        routed.check_size(others, budget)
    }

    /// Collects each group's routed shards into a matrix; `name` gives the
    /// matrix of a group its name.
    fn route_shards(
        &self,
        shards: &[RunnerShard],
        list: ShardList,
        at: &PlanLocation,
        name: impl Fn(&JobGroup) -> JobGroup,
    ) -> GroupMatrices {
        self.groups
            .keys()
            .map(|group| {
                let entries = shards
                    .iter()
                    .map(|shard| &shard.entry)
                    .filter(|entry| entry.group == *group);
                let named = name(group);
                let route =
                    |entry: &MatrixEntry| entry.route(named.clone(), list, at);
                (name(group), entries.map(route).collect())
            })
            .collect()
    }
}

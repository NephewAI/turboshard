//! The [`ShardPlan`] type: what the planner decided, ready for the matrices and
//! `plan.json`.

mod planned;
mod summary;

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::error::PlanError;
use crate::names::{JobGroup, TaskHash};
use crate::plan_note::PlanNote;
use crate::shards::matrix::{GroupMatrices, MatrixEntry};
use crate::shards::runner::RunnerShard;
use crate::shards::unit::ShardUnit;
use crate::tasks::explanation::TaskExplanation;
use crate::tasks::input::TaskKey;

pub use planned::{PlannedTask, ShardRef};
pub use summary::{GroupSummary, PoolUse, ReportCount, SkippedTasks};

/// The size limit of one group's matrix output, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MatrixBytes(pub usize);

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

impl MatrixBytes {
    /// The matrix output limit in bytes: GitHub allows 1 MB per job output, and
    /// this leaves room for the rest.
    pub const OUTPUT: Self = Self(900_000);
}

impl ShardPlan {
    /// # Bounded Matrices
    ///
    /// Returns one matrix per job group. A group's entries lose their hashes
    /// when they exceed the output limit.
    pub fn bounded_matrices(&self) -> Result<GroupMatrices, PlanError> {
        self.fit_matrices(&self.shards, MatrixBytes::OUTPUT, JobGroup::clone)
    }

    /// # Left Matrices
    ///
    /// Returns the same matrices for the shards to run if the other run fails.
    /// Each group is named `left-<group>`.
    pub fn left_matrices(&self) -> Result<GroupMatrices, PlanError> {
        let name = |group: &JobGroup| JobGroup(format!("left-{group}"));
        self.fit_matrices(&self.left, MatrixBytes::OUTPUT, name)
    }

    /// Collects each group's entries into a matrix, dropping the hashes of a
    /// group that is over the limit.
    pub(crate) fn fit_matrices(
        &self,
        shards: &[RunnerShard],
        limit: MatrixBytes,
        name: impl Fn(&JobGroup) -> JobGroup,
    ) -> Result<GroupMatrices, PlanError> {
        self.groups
            .keys()
            .map(|group| {
                let entries: Vec<&MatrixEntry> = shards
                    .iter()
                    .map(|shard| &shard.entry)
                    .filter(|entry| entry.group == *group)
                    .collect();
                let size = serde_json::to_vec(&entries)
                    .map_err(|error| PlanError::Json(error.to_string()))?
                    .len();
                let entries = if size > limit.0 {
                    entries
                        .into_iter()
                        .map(MatrixEntry::without_hashes)
                        .collect()
                } else {
                    entries.into_iter().cloned().collect()
                };
                Ok((name(group), entries))
            })
            .collect()
    }
}

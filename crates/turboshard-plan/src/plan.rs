//! The plan: what the planner decided, ready for matrices and plan.json.

mod planned;
mod report;
mod runners;

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::error::PlanError;
use crate::explain::TaskExplanation;
use crate::matrix::{GroupMatrices, MatrixEntry};
use crate::names::{JobGroup, TaskHash};
use crate::note::PlanNote;
use crate::shard::RunnerShard;
use crate::task::TaskKey;
use crate::units::ShardUnit;

pub use planned::{PlannedTask, ShardRef};
pub use report::{GroupSummary, PoolUse, ReportCount, SkippedTasks};

/// The size limit of one group's matrix output, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixBytes(pub usize);

/// The plan written as JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanJson(pub String);

/// The version of plan.json's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PlanVersion(pub u8);

/// What the planner decided for one request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShardPlan {
    /// The shape of this document.
    pub version: PlanVersion,
    /// Each pool's use.
    pub pools: Vec<PoolUse>,
    /// Each job group's totals.
    pub groups: IndexMap<JobGroup, GroupSummary>,
    /// The planned tasks, sorted by id.
    pub tasks: Vec<PlannedTask>,
    /// What was left out.
    pub skipped: SkippedTasks,
    /// Every task's hash in the graph, hit or miss.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The units.
    pub units: Vec<ShardUnit>,
    /// The shards, by group and position.
    pub shards: Vec<RunnerShard>,
    /// With `defer-to`: the shards to run if the other run fails.
    pub left: Vec<RunnerShard>,
    /// With `defer-to`: the tasks left out.
    pub deferred: Vec<TaskKey>,
    /// Warnings.
    pub notes: Vec<PlanNote>,
    /// Reasons for the tasks the `explain` input named.
    pub explanations: Vec<TaskExplanation>,
}

impl MatrixBytes {
    /// GitHub's job output limit is 1 MB; this leaves room for the rest.
    pub const OUTPUT: Self = Self(900_000);
}

impl ShardPlan {
    /// One matrix per job group, under the output limit by dropping hashes.
    pub fn bounded_matrices(&self) -> Result<GroupMatrices, PlanError> {
        Self::fit_matrices(
            &self.shards,
            self.groups.keys(),
            MatrixBytes::OUTPUT,
            JobGroup::clone,
        )
    }

    /// The same for the shards to run if the other run fails: `left-<group>`.
    pub fn left_matrices(&self) -> Result<GroupMatrices, PlanError> {
        let name = |group: &JobGroup| JobGroup(format!("left-{group}"));
        Self::fit_matrices(
            &self.left,
            self.groups.keys(),
            MatrixBytes::OUTPUT,
            name,
        )
    }

    /// Matrices with a limit of your own, for each group.
    pub fn matrices_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<GroupMatrices, PlanError> {
        Self::fit_matrices(
            &self.shards,
            self.groups.keys(),
            limit,
            JobGroup::clone,
        )
    }

    /// Collects each group's entries, dropping the hashes of one over limit.
    fn fit_matrices<'g>(
        shards: &[RunnerShard],
        groups: impl Iterator<Item = &'g JobGroup>,
        limit: MatrixBytes,
        name: impl Fn(&JobGroup) -> JobGroup,
    ) -> Result<GroupMatrices, PlanError> {
        groups
            .map(|group| {
                let entries: Vec<&MatrixEntry> = shards
                    .iter()
                    .map(|shard| &shard.entry)
                    .filter(|entry| entry.group == *group)
                    .collect();
                let size = serde_json::to_vec(&entries)?.len();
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

    /// The plan as one line of JSON: the same request gives the same bytes.
    pub fn to_json(&self) -> Result<PlanJson, PlanError> {
        Ok(PlanJson(serde_json::to_string(self)?))
    }
}

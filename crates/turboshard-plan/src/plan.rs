//! The plan: what the planner decided, ready for matrices and plan.json.

mod planned;
mod report;
mod runners;

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::error::PlanError;
use crate::explain::Explanation;
use crate::matrix::{Matrices, MatrixEntry};
use crate::names::{JobGroup, TaskHash};
use crate::note::Note;
use crate::shard::Shard;
use crate::task::TaskKey;
use crate::units::Unit;

pub use planned::{PlannedTask, ShardRef};
pub use report::{Count, GroupSummary, PoolUse, Skipped};

/// The size limit of one group's matrix output, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixBytes(pub usize);

/// The plan written as JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Json(pub String);

/// The version of plan.json's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PlanVersion(pub u8);

/// What the planner decided for one request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    /// The shape of this document.
    pub version: PlanVersion,
    /// Each pool's use.
    pub pools: Vec<PoolUse>,
    /// Each job group's totals.
    pub groups: IndexMap<JobGroup, GroupSummary>,
    /// The planned tasks, sorted by id.
    pub tasks: Vec<PlannedTask>,
    /// What was left out.
    pub skipped: Skipped,
    /// Every task's hash in the graph, hit or miss.
    pub hashes: BTreeMap<TaskKey, TaskHash>,
    /// The units.
    pub units: Vec<Unit>,
    /// The shards, by group and position.
    pub shards: Vec<Shard>,
    /// With `defer-to`: the shards to run if the other run fails.
    pub left: Vec<Shard>,
    /// With `defer-to`: the tasks left out.
    pub deferred: Vec<TaskKey>,
    /// Warnings.
    pub notes: Vec<Note>,
    /// Reasons for the tasks the `explain` input named.
    pub explanations: Vec<Explanation>,
}

impl MatrixBytes {
    /// GitHub's job output limit is 1 MB; this leaves room for the rest.
    pub const OUTPUT: Self = Self(900_000);
}

impl Plan {
    /// One matrix per job group, under the output limit by dropping hashes.
    pub fn matrices(&self) -> Result<Matrices, PlanError> {
        Self::fit(
            &self.shards,
            self.groups.keys(),
            MatrixBytes::OUTPUT,
            JobGroup::clone,
        )
    }

    /// The same for the shards to run if the other run fails: `left-<group>`.
    pub fn left_matrices(&self) -> Result<Matrices, PlanError> {
        let name = |group: &JobGroup| JobGroup(format!("left-{group}"));
        Self::fit(&self.left, self.groups.keys(), MatrixBytes::OUTPUT, name)
    }

    /// Matrices with a limit of your own, for each group.
    pub fn matrices_within(
        &self,
        limit: MatrixBytes,
    ) -> Result<Matrices, PlanError> {
        Self::fit(&self.shards, self.groups.keys(), limit, JobGroup::clone)
    }

    /// Collects each group's entries, dropping the hashes of one over limit.
    fn fit<'g>(
        shards: &[Shard],
        groups: impl Iterator<Item = &'g JobGroup>,
        limit: MatrixBytes,
        name: impl Fn(&JobGroup) -> JobGroup,
    ) -> Result<Matrices, PlanError> {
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
    pub fn to_json(&self) -> Result<Json, PlanError> {
        Ok(Json(serde_json::to_string(self)?))
    }
}

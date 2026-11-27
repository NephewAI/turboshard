//! The plan: what the planner decided, ready to render as matrices and plan.json.

use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::Serialize;

use crate::cache::CacheState;
use crate::context::ShardIndex;
use crate::error::PlanError;
use crate::explain::Explanation;
use crate::free::FreeRunners;
use crate::matrix::{Matrices, MatrixEntry};
use crate::names::{CapName, HashReason, JobGroup, PoolName, TaskHash};
use crate::note::Note;
use crate::routing::UnitIndex;
use crate::runner_count::RunnerCount;
use crate::shard::Shard;
use crate::tag::Tag;
use crate::task::TaskKey;
use crate::time::Seconds;
use crate::units::Unit;
use crate::weigh::Weight;

/// A count of tasks, units or shards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Count(pub u32);

/// A shard's place in plan.json: `linux/31`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardRef {
    /// The job group.
    pub group: JobGroup,
    /// The position in the group.
    pub index: ShardIndex,
}

/// The size limit of one group's matrix output, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixLimit(pub usize);

/// The plan written as JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Json(pub String);

/// The version of plan.json's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PlanVersion(pub u8);

/// A task that was planned, and where it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlannedTask {
    /// The task's id.
    pub id: TaskKey,
    /// Turbo's hash, when it has one.
    pub hash: Option<TaskHash>,
    /// Why turbo has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash_reason: Option<HashReason>,
    /// How it stood with the remote cache.
    pub cache: CacheState,
    /// Its tags and its package's.
    pub tags: Vec<Tag>,
    /// The capabilities it needs.
    pub needs: Vec<CapName>,
    /// What it is planned at.
    pub weight: Weight,
    /// Its unit.
    pub unit: UnitIndex,
    /// Its shard.
    pub shard: ShardRef,
}

/// What a job group came to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct GroupSummary {
    /// Units in the group.
    pub units: Count,
    /// Planned seconds in the group.
    pub planned_seconds: Seconds,
    /// Runners the formula wanted.
    pub wanted: RunnerCount,
    /// Shards the group got.
    pub shards: RunnerCount,
}

/// How much one pool was used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PoolUse {
    /// The pool.
    pub name: PoolName,
    /// A fixed fleet's free runners; none for a pool with no limit.
    pub free: Option<FreeRunners>,
    /// Shards sent to it.
    pub shards: RunnerCount,
}

/// Tasks the plan left out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Skipped {
    /// Planned tasks that hit the remote cache.
    pub cache_hits: Count,
    /// Tasks `defer-to` left out.
    pub deferred: Count,
}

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

impl MatrixLimit {
    /// GitHub's limit on a job output is 1 MB; this leaves room for the rest of it.
    pub const OUTPUT: Self = Self(900_000);
}

impl std::fmt::Display for ShardRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.group, self.index.0)
    }
}

impl Serialize for ShardRef {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl Plan {
    /// One matrix per job group, each entry under the output limit by dropping hashes if needed.
    pub fn matrices(&self) -> Result<Matrices, PlanError> {
        Self::fit(
            &self.shards,
            self.groups.keys(),
            MatrixLimit::OUTPUT,
            JobGroup::clone,
        )
    }

    /// The same for the shards to run if the other run fails, as `left-<group>`.
    pub fn left_matrices(&self) -> Result<Matrices, PlanError> {
        let name = |group: &JobGroup| JobGroup(format!("left-{group}"));
        Self::fit(&self.left, self.groups.keys(), MatrixLimit::OUTPUT, name)
    }

    /// Matrices with a limit of your own, for each group.
    pub fn matrices_within(
        &self,
        limit: MatrixLimit,
    ) -> Result<Matrices, PlanError> {
        Self::fit(&self.shards, self.groups.keys(), limit, JobGroup::clone)
    }

    /// Collects each group's entries, and drops the hashes of a group over the limit.
    fn fit<'g>(
        shards: &[Shard],
        groups: impl Iterator<Item = &'g JobGroup>,
        limit: MatrixLimit,
        name: impl Fn(&JobGroup) -> JobGroup,
    ) -> Result<Matrices, PlanError> {
        let mut matrices = Matrices::new();
        for group in groups {
            let entries: Vec<MatrixEntry> = shards
                .iter()
                .filter(|shard| shard.entry.group == *group)
                .map(|shard| shard.entry.clone())
                .collect();
            let size = serde_json::to_vec(&entries)?.len();
            let entries = if size > limit.0 {
                entries.iter().map(MatrixEntry::without_hashes).collect()
            } else {
                entries
            };
            matrices.insert(name(group), entries);
        }
        Ok(matrices)
    }

    /// The plan as one line of JSON: the same request gives the same bytes.
    pub fn to_json(&self) -> Result<Json, PlanError> {
        Ok(Json(serde_json::to_string(self)?))
    }

    /// Shards of each job group.
    #[must_use]
    pub fn runners_per_group(&self) -> BTreeMap<JobGroup, RunnerCount> {
        let mut groups: BTreeMap<JobGroup, u16> = BTreeMap::new();
        for shard in &self.shards {
            let count = groups.entry(shard.entry.group.clone()).or_default();
            *count = count.saturating_add(1);
        }
        groups
            .into_iter()
            .map(|(group, count)| (group, RunnerCount(count)))
            .collect()
    }

    /// Shards sent to one pool.
    #[must_use]
    pub fn runners_on(&self, pool: &PoolName) -> RunnerCount {
        let shards = self
            .shards
            .iter()
            .filter(|shard| shard.entry.pool == *pool)
            .count();
        RunnerCount(u16::try_from(shards).unwrap_or(u16::MAX))
    }

    /// Whether the plan queued shards on a full fixed fleet.
    #[must_use]
    pub fn queues_on(&self, pool: &PoolName) -> bool {
        let queued = |note: &Note| match note {
            Note::Queued { pool: queued, .. } => queued == pool,
            Note::MatrixFull { .. } => false,
        };
        self.notes.iter().any(queued)
    }
}

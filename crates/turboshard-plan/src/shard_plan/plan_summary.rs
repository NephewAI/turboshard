//! What a plan came to: counts per group, per pool, and what it skipped.

use serde::Serialize;

use crate::duration::{DurationMillis, DurationSeconds};
use crate::free_fleet::FreeRunners;
use crate::names::{JobGroup, PoolName};
use crate::plan_layout::PlanLayout;
use crate::prepared_request::PreparedRequest;
use crate::runner_count::RunnerCount;
use crate::runner_pool::{FleetKind, RunnerPool};
use crate::selected_tasks::{SelectedTasks, TaskVerdict};

/// A count in a plan summary: tasks, units or shards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ReportCount(pub u32);

/// What a job group came to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct GroupSummary {
    /// Units in the group.
    pub units: ReportCount,
    /// Planned seconds in the group.
    pub planned_seconds: DurationSeconds,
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
pub struct SkippedTasks {
    /// Planned tasks that hit the remote cache.
    pub cache_hits: ReportCount,
    /// Tasks `defer-to` left out.
    pub deferred: ReportCount,
}

impl ReportCount {
    /// A count of items, held to what the type holds.
    pub(crate) fn from_total(total: usize) -> Self {
        Self(u32::try_from(total).unwrap_or(u32::MAX))
    }
}

impl SkippedTasks {
    /// Planned tasks that hit the cache, and tasks `defer-to` left out.
    pub(crate) fn from_selection(
        selected: &SelectedTasks,
        deferred: usize,
    ) -> Self {
        let hits = selected.verdicts.iter();
        let hits = hits.filter(|(_, verdict)| *verdict == TaskVerdict::Hit);
        Self {
            cache_hits: ReportCount::from_total(hits.count()),
            deferred: ReportCount::from_total(deferred),
        }
    }
}

impl PoolUse {
    /// One pool's free runners and shards.
    pub(crate) fn from_pool(
        prepared: &PreparedRequest<'_>,
        layout: &PlanLayout,
        pool: &RunnerPool,
    ) -> Self {
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.pool == pool.name);
        let free = match pool.fleet {
            FleetKind::Unlimited => None,
            FleetKind::Fixed => {
                let free = prepared.request.free.get(&pool.name);
                Some(free.copied().unwrap_or_default())
            }
        };
        Self {
            name: pool.name.clone(),
            free,
            shards: RunnerCount::from_shards(shards.count()),
        }
    }
}

impl GroupSummary {
    /// One job group's totals.
    pub(crate) fn from_layout(layout: &PlanLayout, group: &JobGroup) -> Self {
        let classes = layout.classes.iter().filter(|c| c.group == *group);
        let (units, time) = classes.fold(
            (0usize, DurationMillis(0)),
            |(units, time), class| {
                let units = units.saturating_add(class.units.len());
                (units, time.saturating_plus(class.duration))
            },
        );
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.group == *group);
        let wanted = layout.placed.wanted.get(group);
        Self {
            units: ReportCount::from_total(units),
            planned_seconds: DurationSeconds::from(time),
            wanted: wanted.copied().unwrap_or_default(),
            shards: RunnerCount::from_shards(shards.count()),
        }
    }
}

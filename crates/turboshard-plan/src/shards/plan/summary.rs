//! What a plan came to: counts per group, per pool, and what it skipped.

use std::time::Duration;

use bolero_generator::TypeGenerator;
use serde::Serialize;
use serde_with::{DurationSeconds, serde_as};

use crate::duration::round_up_seconds;
use crate::names::{JobGroup, PoolName};
use crate::request::prepared::PreparedRequest;
use crate::runners::count::RunnerCount;
use crate::runners::fleet::FreeRunners;
use crate::runners::pool::{FleetKind, RunnerPool};
use crate::shards::layout::PlanLayout;
use crate::tasks::selected::{SelectedTasks, TaskVerdict};

/// A count in a plan summary or an error: tasks, units, shards or classes.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct ReportCount(pub u32);

impl std::fmt::Display for ReportCount {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(out)
    }
}

/// What a job group came to.
#[serde_as]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct GroupSummary {
    /// Units in the group.
    pub units: ReportCount,
    /// Planned seconds in the group.
    #[serde_as(as = "DurationSeconds")]
    pub planned_seconds: Duration,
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

impl From<usize> for ReportCount {
    /// A count of items, held to what the type holds.
    fn from(total: usize) -> Self {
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
            cache_hits: ReportCount::from(hits.count()),
            deferred: ReportCount::from(deferred),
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
            shards: RunnerCount::from(shards.count()),
        }
    }
}

impl GroupSummary {
    /// One job group's totals.
    pub(crate) fn from_layout(layout: &PlanLayout, group: &JobGroup) -> Self {
        let classes = layout.classes.iter().filter(|c| c.group == *group);
        let (units, time) =
            classes.fold((0usize, Duration::ZERO), |(units, time), class| {
                let units = units.saturating_add(class.units.len());
                (units, time.saturating_add(class.duration))
            });
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.group == *group);
        let wanted = layout.placed.wanted.get(group);
        Self {
            units: ReportCount::from(units),
            planned_seconds: round_up_seconds(time),
            wanted: wanted.copied().unwrap_or_default(),
            shards: RunnerCount::from(shards.count()),
        }
    }
}

#[cfg(test)]
mod tests;

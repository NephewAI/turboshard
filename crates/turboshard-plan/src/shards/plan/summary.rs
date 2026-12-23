//! The summary types of a plan: counts per group and per pool, and the tasks
//! the plan skipped.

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

/// # Report Count
///
/// A count in a plan summary or in an error, such as a number of tasks, units,
/// shards or classes.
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

/// # Group Summary
///
/// The totals of one job group: its units, its planned time and its runners.
#[serde_as]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct GroupSummary {
    /// The number of units in the group.
    pub units: ReportCount,
    /// The planned time of the group, in whole seconds.
    #[serde_as(as = "DurationSeconds")]
    pub planned_seconds: Duration,
    /// The number of runners that the formula wanted for the group.
    pub wanted: RunnerCount,
    /// The number of shards that the group received.
    pub shards: RunnerCount,
}

/// # Pool Use
///
/// How much one pool was used in the plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PoolUse {
    /// The pool's name.
    pub name: PoolName,
    /// The number of free runners in a fixed fleet, or `None` for a pool with
    /// no limit.
    pub free: Option<FreeRunners>,
    /// The number of shards sent to the pool.
    pub shards: RunnerCount,
}

/// # Skipped Tasks
///
/// The tasks that the plan left out and the reason it left them out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SkippedTasks {
    /// The number of planned tasks that hit the remote cache.
    pub cache_hits: ReportCount,
    /// The number of tasks that `defer-to` left out.
    pub deferred: ReportCount,
    /// The number of tasks left out because a recorded trace matched.
    pub traced: ReportCount,
}

impl From<usize> for ReportCount {
    /// Converts a count of items, capped at the largest value the type holds.
    fn from(total: usize) -> Self {
        Self(u32::try_from(total).unwrap_or(u32::MAX))
    }
}

impl SkippedTasks {
    /// Counts the planned tasks that hit the cache, and takes the number of
    /// tasks that `defer-to` left out.
    pub(crate) fn from_selection(
        selected: &SelectedTasks,
        deferred: usize,
    ) -> Self {
        let hits = selected.verdicts.iter();
        let hits = hits.filter(|(_, verdict)| *verdict == TaskVerdict::Hit);
        Self {
            traced: ReportCount::from(
                selected
                    .verdicts
                    .iter()
                    .filter(|(_, verdict)| *verdict == TaskVerdict::Traced)
                    .count(),
            ),
            cache_hits: ReportCount::from(hits.count()),
            deferred: ReportCount::from(deferred),
        }
    }
}

impl PoolUse {
    /// Builds the use of one pool: its free runners and the shards sent to it.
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
                let census = prepared.request.fleets.get(&pool.name);
                Some(census.map(|census| census.free).unwrap_or_default())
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
    /// Builds the totals of one job group from the layout.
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
mod summary_tests;

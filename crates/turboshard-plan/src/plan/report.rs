//! What a plan came to: counts per group, per pool, and what it skipped.

use serde::Serialize;

use crate::free::FreeRunners;
use crate::layout::Layout;
use crate::names::{JobGroup, PoolName};
use crate::pool::{Fleet, Pool};
use crate::prepared::Prepared;
use crate::runner_count::RunnerCount;
use crate::select::{Selected, Verdict};
use crate::time::{Milliseconds, Seconds};

/// A count of tasks, units or shards.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Count(pub u32);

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

impl Count {
    /// A count of items, held to what the type holds.
    pub(crate) fn of(total: usize) -> Self {
        Self(u32::try_from(total).unwrap_or(u32::MAX))
    }
}

impl Skipped {
    /// Planned tasks that hit the cache, and tasks `defer-to` left out.
    pub(crate) fn of(selected: &Selected, deferred: usize) -> Self {
        let hits = selected.verdicts.iter();
        let hits = hits.filter(|(_, verdict)| *verdict == Verdict::Hit);
        Self {
            cache_hits: Count::of(hits.count()),
            deferred: Count::of(deferred),
        }
    }
}

impl PoolUse {
    /// One pool's free runners and shards.
    pub(crate) fn of(
        prepared: &Prepared<'_>,
        layout: &Layout,
        pool: &Pool,
    ) -> Self {
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.pool == pool.name);
        let free = match pool.fleet {
            Fleet::Unlimited => None,
            Fleet::Fixed => {
                let free = prepared.request.free.get(&pool.name);
                Some(free.copied().unwrap_or_default())
            }
        };
        Self {
            name: pool.name.clone(),
            free,
            shards: RunnerCount::of(shards.count()),
        }
    }
}

impl GroupSummary {
    /// One job group's totals.
    pub(crate) fn of(layout: &Layout, group: &JobGroup) -> Self {
        let classes = layout.classes.iter().filter(|c| c.group == *group);
        let (units, time) =
            classes.fold((0usize, Milliseconds(0)), |(units, time), class| {
                let units = units.saturating_add(class.units.len());
                (units, time.plus(class.duration))
            });
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.group == *group);
        let wanted = layout.placed.wanted().get(group);
        Self {
            units: Count::of(units),
            planned_seconds: Seconds::from(time),
            wanted: wanted.copied().unwrap_or_default(),
            shards: RunnerCount::of(shards.count()),
        }
    }
}

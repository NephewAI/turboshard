//! Assembling the plan from its layouts.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::explain::Explanation;
use crate::layout::Layout;
use crate::names::{JobGroup, TaskHash};
use crate::plan::{Count, GroupSummary, Plan, PlanVersion, PoolUse, Skipped};
use crate::pool::{Fleet, Pool};
use crate::prepared::Prepared;
use crate::runner_count::RunnerCount;
use crate::select::{Selected, Verdict};
use crate::task::TaskKey;
use crate::time::{Milliseconds, Seconds};
use crate::units::UnitData;

impl Count {
    /// A count of items, held to what the type holds.
    fn of(total: usize) -> Self {
        Self(u32::try_from(total).unwrap_or(u32::MAX))
    }
}

impl RunnerCount {
    /// A count of shards, held to what the type holds.
    fn of(total: usize) -> Self {
        Self(u16::try_from(total).unwrap_or(u16::MAX))
    }
}

impl Plan {
    /// Puts the main layout, the left layout and the explanations together.
    pub(crate) fn assemble(
        prepared: &Prepared<'_>,
        selected: &Selected,
        layout: Layout,
        left: Option<Layout>,
        explanations: Vec<Explanation>,
    ) -> Self {
        let deferred: Vec<TaskKey> = left
            .iter()
            .flat_map(|left| left.tasks.iter().map(|task| task.id.clone()))
            .collect();
        let mut notes = layout.notes();
        notes.extend(left.iter().flat_map(Layout::notes));
        Self {
            version: PlanVersion(1),
            pools: Self::pool_use(prepared, &layout),
            groups: Self::summaries(prepared, &layout),
            tasks: layout.tasks,
            skipped: Self::skipped(selected, deferred.len()),
            hashes: Self::hashes(prepared),
            units: UnitData::reported(&layout.units),
            shards: layout.shards,
            left: left.map(|left| left.shards).unwrap_or_default(),
            deferred,
            notes,
            explanations,
        }
    }

    /// Planned tasks that hit the cache, and tasks `defer-to` left out.
    fn skipped(selected: &Selected, deferred: usize) -> Skipped {
        let hits = selected.verdicts.iter();
        let hits = hits.filter(|(_, verdict)| *verdict == Verdict::Hit);
        Skipped {
            cache_hits: Count::of(hits.count()),
            deferred: Count::of(deferred),
        }
    }

    /// Every task's hash in the graph, hit or miss.
    fn hashes(prepared: &Prepared<'_>) -> BTreeMap<TaskKey, TaskHash> {
        let nodes = prepared.graph.nodes.iter();
        nodes
            .filter_map(|node| Some((node.id.clone(), node.task.hash.clone()?)))
            .collect()
    }

    /// Each pool's free runners and shards.
    fn pool_use(prepared: &Prepared<'_>, layout: &Layout) -> Vec<PoolUse> {
        let pools = prepared.request.pools.iter();
        pools
            .map(|pool| Self::one_pool(prepared, layout, pool))
            .collect()
    }

    /// One pool's free runners and shards.
    fn one_pool(
        prepared: &Prepared<'_>,
        layout: &Layout,
        pool: &Pool,
    ) -> PoolUse {
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.pool == pool.name);
        let free = match pool.fleet {
            Fleet::Unlimited => None,
            Fleet::Fixed => {
                let free = prepared.request.free.get(&pool.name);
                Some(free.copied().unwrap_or_default())
            }
        };
        PoolUse {
            name: pool.name.clone(),
            free,
            shards: RunnerCount::of(shards.count()),
        }
    }

    /// Each job group's totals, empty groups included.
    fn summaries(
        prepared: &Prepared<'_>,
        layout: &Layout,
    ) -> IndexMap<JobGroup, GroupSummary> {
        let groups = prepared.groups();
        groups
            .into_iter()
            .map(|group| {
                let summary = Self::summary(layout, &group);
                (group, summary)
            })
            .collect()
    }

    /// One job group's totals.
    fn summary(layout: &Layout, group: &JobGroup) -> GroupSummary {
        let classes = layout.classes.iter().filter(|c| c.group == *group);
        let (units, time) =
            classes.fold((0usize, Milliseconds(0)), |(units, time), class| {
                let units = units.saturating_add(class.units.len());
                (units, time.plus(class.duration))
            });
        let shards = layout.shards.iter();
        let shards = shards.filter(|shard| shard.entry.group == *group);
        GroupSummary {
            units: Count::of(units),
            planned_seconds: Seconds::from(time),
            wanted: layout
                .placed
                .wanted()
                .get(group)
                .copied()
                .unwrap_or_default(),
            shards: RunnerCount::of(shards.count()),
        }
    }
}

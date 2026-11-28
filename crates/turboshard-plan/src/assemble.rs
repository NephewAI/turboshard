//! Assembling the plan from its layouts.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::explain::Explanation;
use crate::layout::Layout;
use crate::names::{JobGroup, TaskHash};
use crate::plan::{GroupSummary, Plan, PlanVersion, PoolUse, Skipped};
use crate::prepared::Prepared;
use crate::select::Selected;
use crate::task::TaskKey;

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
        let notes = layout
            .notes()
            .into_iter()
            .chain(left.iter().flat_map(Layout::notes))
            .collect();
        Self {
            version: PlanVersion(1),
            pools: Self::pool_use(prepared, &layout),
            groups: Self::summaries(prepared, &layout),
            tasks: layout.tasks,
            skipped: Skipped::of(selected, deferred.len()),
            hashes: Self::hashes(prepared),
            units: layout.units,
            shards: layout.shards,
            left: left.map(|left| left.shards).unwrap_or_default(),
            deferred,
            notes,
            explanations,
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
        let used = pools.map(|pool| PoolUse::of(prepared, layout, pool));
        used.collect()
    }

    /// Each job group's totals, empty groups included.
    fn summaries(
        prepared: &Prepared<'_>,
        layout: &Layout,
    ) -> IndexMap<JobGroup, GroupSummary> {
        let groups = prepared.groups();
        let summarize = |group: JobGroup| {
            let summary = GroupSummary::of(layout, &group);
            (group, summary)
        };
        groups.into_iter().map(summarize).collect()
    }
}

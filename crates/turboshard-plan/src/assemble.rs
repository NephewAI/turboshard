//! Assembling the plan from its layouts.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::explain::TaskExplanation;
use crate::layout::PlanLayout;
use crate::names::{JobGroup, TaskHash};
use crate::plan::{
    GroupSummary, PlanVersion, PoolUse, ShardPlan, SkippedTasks,
};
use crate::prepared::PreparedRequest;
use crate::select::SelectedTasks;
use crate::task::TaskKey;

impl ShardPlan {
    /// Puts the main layout, the left layout and the explanations together.
    pub(crate) fn assemble_plan(
        prepared: &PreparedRequest<'_>,
        selected: &SelectedTasks,
        layout: PlanLayout,
        left: Option<PlanLayout>,
        explanations: Vec<TaskExplanation>,
    ) -> Self {
        let deferred: Vec<TaskKey> = left
            .iter()
            .flat_map(|left| left.tasks.iter().map(|task| task.id.clone()))
            .collect();
        let notes = layout
            .placement_notes()
            .into_iter()
            .chain(left.iter().flat_map(PlanLayout::placement_notes))
            .collect();
        Self {
            version: PlanVersion(1),
            pools: Self::summarize_pool_use(prepared, &layout),
            groups: Self::group_summaries(prepared, &layout),
            tasks: layout.tasks,
            skipped: SkippedTasks::from_selection(selected, deferred.len()),
            hashes: Self::graph_hashes(prepared),
            units: layout.units,
            shards: layout.shards,
            left: left.map(|left| left.shards).unwrap_or_default(),
            deferred,
            notes,
            explanations,
        }
    }

    /// Every task's hash in the graph, hit or miss.
    fn graph_hashes(
        prepared: &PreparedRequest<'_>,
    ) -> BTreeMap<TaskKey, TaskHash> {
        let tasks = prepared.tasks.iter();
        tasks
            .filter_map(|(id, task)| Some(((*id).clone(), task.hash.clone()?)))
            .collect()
    }

    /// Each pool's free runners and shards.
    fn summarize_pool_use(
        prepared: &PreparedRequest<'_>,
        layout: &PlanLayout,
    ) -> Vec<PoolUse> {
        let pools = prepared.request.pools.iter();
        let used = pools.map(|pool| PoolUse::from_pool(prepared, layout, pool));
        used.collect()
    }

    /// Each job group's totals, empty groups included.
    fn group_summaries(
        prepared: &PreparedRequest<'_>,
        layout: &PlanLayout,
    ) -> IndexMap<JobGroup, GroupSummary> {
        let groups = prepared.request.job_groups();
        let summarize = |group: JobGroup| {
            let summary = GroupSummary::from_layout(layout, &group);
            (group, summary)
        };
        groups.into_iter().map(summarize).collect()
    }
}

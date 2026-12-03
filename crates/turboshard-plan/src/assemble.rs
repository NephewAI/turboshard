//! Assembling the plan from its layouts.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::names::{JobGroup, TaskHash};
use crate::plan_layout::PlanLayout;
use crate::prepared_request::PreparedRequest;
use crate::selected_tasks::SelectedTasks;
use crate::shard_plan::{
    GroupSummary, PlanVersion, PoolUse, ShardPlan, SkippedTasks,
};
use crate::task::TaskKey;
use crate::task_explanation::TaskExplanation;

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
        let held = left.iter().chain([&layout]);
        let notes = held.flat_map(|held| held.placed.notes.clone()).collect();
        Self {
            version: PlanVersion(2),
            pools: Self::summarize_pool_use(prepared, &layout),
            groups: Self::summarize_groups(prepared, &layout),
            tasks: layout.tasks,
            skipped: SkippedTasks::from_selection(selected, deferred.len()),
            hashes: Self::collect_graph_hashes(prepared),
            units: layout.units,
            shards: layout.shards,
            left: left.map(|left| left.shards).unwrap_or_default(),
            deferred,
            notes,
            explanations,
        }
    }

    /// Every task's hash in the graph, hit or miss.
    fn collect_graph_hashes(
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
    fn summarize_groups(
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

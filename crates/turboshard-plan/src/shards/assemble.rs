//! Assembly of the final [`ShardPlan`] from the main layout, the left layout
//! and the explanations.

use std::collections::BTreeMap;

use indexmap::IndexMap;

use crate::names::{JobGroup, TaskHash};
use crate::request::prepared::PreparedRequest;
use crate::runners::pool::RunnerPool;
use crate::shards::layout::PlanLayout;
use crate::shards::plan::{
    GroupSummary, PoolUse, ShardPlan, SkippedTasks, TracedTask,
};
use crate::tasks::explanation::TaskExplanation;
use crate::tasks::input::TaskKey;
use crate::tasks::selected::SelectedTasks;

impl ShardPlan {
    /// Builds the plan from the main layout, the optional left layout and the
    /// explanations.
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
            pools: Self::summarize_pool_use(prepared, &layout),
            groups: Self::summarize_groups(prepared, &layout),
            tasks: layout.tasks,
            skipped: SkippedTasks::from_selection(selected, deferred.len()),
            traced: Self::list_traced(prepared, selected),
            hashes: Self::collect_graph_hashes(prepared),
            units: layout.units,
            shards: layout.shards,
            left: left.map(|left| left.shards).unwrap_or_default(),
            deferred,
            notes,
            explanations,
        }
    }

    /// Lists the tasks a trace vouches for, with the time the plan gave each.
    fn list_traced(
        prepared: &PreparedRequest<'_>,
        selected: &SelectedTasks,
    ) -> Vec<TracedTask> {
        let weights = prepared.weights.iter();
        let found = selected.traced.iter().filter_map(|at| {
            let (id, _) = prepared.find_task_at(*at)?;
            let weight = weights.clone().nth(*at)?;
            Some(TracedTask {
                id: id.clone(),
                weight: weight.duration,
            })
        });
        let mut listed: Vec<TracedTask> = found.collect();
        listed.sort_by(|a, b| a.id.cmp(&b.id));
        listed
    }

    /// Collects the hash of every task in the graph, whether it hit the cache
    /// or missed.
    fn collect_graph_hashes(
        prepared: &PreparedRequest<'_>,
    ) -> BTreeMap<TaskKey, TaskHash> {
        let tasks = prepared.tasks.iter();
        tasks
            .filter_map(|(id, task)| Some(((*id).clone(), task.hash.clone()?)))
            .collect()
    }

    /// Summarizes each pool's free runners and shards.
    fn summarize_pool_use(
        prepared: &PreparedRequest<'_>,
        layout: &PlanLayout,
    ) -> Vec<PoolUse> {
        let pools = prepared.request.pools.iter();
        let used = pools.map(|pool| PoolUse::from_pool(prepared, layout, pool));
        used.collect()
    }

    /// Summarizes each job group's totals, including groups with no shards.
    fn summarize_groups(
        prepared: &PreparedRequest<'_>,
        layout: &PlanLayout,
    ) -> IndexMap<JobGroup, GroupSummary> {
        let groups = RunnerPool::list_job_groups(&prepared.request.pools);
        let summarize = |group: JobGroup| {
            let summary = GroupSummary::from_layout(layout, &group);
            (group, summary)
        };
        groups.into_iter().map(summarize).collect()
    }
}

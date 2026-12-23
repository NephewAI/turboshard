//! The explainer, which builds a reason at each step for each task the
//! `explain` input names.

use std::collections::BTreeSet;

use super::{PlanStep, StepReason, TaskExplanation};
use crate::names::JobGroup;
use crate::request::cache::CacheState;
use crate::request::prepared::PreparedRequest;
use crate::shards::layout::PlanLayout;
use crate::shards::plan::PlannedTask;
use crate::tasks::input::{TaskKey, TurboTask};
use crate::tasks::selected::SelectedTasks;

/// The sources that explanations are drawn from: the request, the verdicts and
/// the layout.
pub(crate) struct TaskExplainer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p PreparedRequest<'a>,
    /// The verdicts that selection gave each task.
    pub(crate) selected: &'p SelectedTasks,
    /// The layout of the tasks that stay in this plan.
    pub(crate) layout: &'p PlanLayout,
    /// The positions of the tasks that `defer-to` left out.
    pub(crate) left: &'p [usize],
}

impl TaskExplainer<'_, '_> {
    /// Explains each task of the `explain` input, in the order given.
    pub(crate) fn explain_all(&self) -> Vec<TaskExplanation> {
        let asked = self.prepared.request.explain.iter();
        asked.map(|task| self.explain_task(task)).collect()
    }

    /// Builds the reasons for one task, including a task that is not in the
    /// graph.
    fn explain_task(&self, id: &TaskKey) -> TaskExplanation {
        let tasks = self.prepared.tasks.iter().enumerate();
        let found = tasks.into_iter().find(|(_, (own, _))| own == id);
        let text = "not in the task graph".to_owned();
        let absent = StepReason::new(PlanStep::Select, text);
        let reasons = found.map_or_else(
            || vec![absent],
            |(at, (_, task))| self.list_node_reasons(at, id, task),
        );
        TaskExplanation {
            task: id.clone(),
            reasons,
        }
    }

    /// Builds the reasons for a task that is in the graph.
    fn list_node_reasons(
        &self,
        at: usize,
        id: &TaskKey,
        task: &TurboTask,
    ) -> Vec<StepReason> {
        let text = self.describe_selection(at, task);
        let selected = StepReason::new(PlanStep::Select, text);
        if self.left.contains(&at) {
            let text = "left out: the other run runs this id and hash";
            let deferred = StepReason::new(PlanStep::Deferred, text.to_owned());
            vec![selected, deferred]
        } else {
            let planned = (self.layout.tasks.iter())
                .find(|task| task.id == *id)
                .into_iter()
                .flat_map(|task| self.list_placed_reasons(task));
            std::iter::once(selected).chain(planned).collect()
        }
    }

    /// Builds the reasons for a task that the plan placed on a shard.
    fn list_placed_reasons(&self, planned: &PlannedTask) -> Vec<StepReason> {
        let join = |items: Vec<String>| items.join(", ");
        let tags = join(planned.tags.iter().map(ToString::to_string).collect());
        let needs =
            join(planned.needs.iter().map(ToString::to_string).collect());
        let (group, number) = (&planned.shard.group, planned.unit.0);
        let unit = self.layout.units.get(number);
        let tasks = unit.into_iter().flat_map(|unit| &unit.tasks);
        let with = join(tasks.map(ToString::to_string).collect());
        let pools = unit
            .map(|unit| self.list_pool_names(&unit.eligible))
            .unwrap_or_default();
        [
            (PlanStep::Needs, format!("tags {tags}; needs {needs}")),
            (PlanStep::Weigh, planned.weight.to_string()),
            (PlanStep::Unit, format!("unit {number} with {with}")),
            (PlanStep::Eligible, format!("eligible pools: {pools}")),
            (PlanStep::Runners, self.describe_runners(group)),
            (
                PlanStep::Placed,
                format!("placed in shard {}", planned.shard),
            ),
        ]
        .into_iter()
        .map(|(step, text)| StepReason::new(step, text))
        .collect()
    }

    /// Describes why selection kept or dropped the task.
    fn describe_selection(&self, at: usize, task: &TurboTask) -> String {
        let hash = task.hash.as_ref();
        let hash = hash.map_or("no hash".to_owned(), ToString::to_string);
        let cache = match self.prepared.resolve_cache_state(task) {
            CacheState::Hit => "hit",
            CacheState::Miss => "miss",
            CacheState::Unknown => "unknown",
        };
        let verdicts = self.selected.verdicts.iter();
        let what = match verdicts
            .into_iter()
            .find(|(position, _)| *position == at)
        {
            None => "not planned: a prerequisite, scriptless, or not reached"
                .to_owned(),
            Some((_, verdict)) if verdict.is_kept() => {
                format!("kept ({verdict:?})")
            }
            Some((_, verdict)) => format!("dropped ({verdict:?})"),
        };
        format!("hash {hash}, cache {cache}; {what}")
    }

    /// Lists the names of the pools at these positions, separated by spaces.
    fn list_pool_names(&self, eligible: &BTreeSet<usize>) -> String {
        let pools = &self.prepared.request.pools;
        let listed = eligible.iter().filter_map(|at| pools.get(*at));
        let names: Vec<String> =
            listed.map(|pool| pool.name.to_string()).collect();
        names.join(" ")
    }

    /// Describes how many runners the group's shards take out of the number it
    /// wanted.
    fn describe_runners(&self, group: &JobGroup) -> String {
        let layout = self.layout;
        let shards = layout.shards.iter();
        let took = shards.filter(|shard| shard.entry.group == *group).count();
        let wanted = &layout.placed.wanted;
        let wanted = wanted.get(group).map_or(0, |count| count.0);
        format!("group {group} took {took} runners, of {wanted} wanted")
    }
}

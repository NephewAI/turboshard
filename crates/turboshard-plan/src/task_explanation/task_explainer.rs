//! The explainer: a reason at each step for one task.

use std::collections::BTreeSet;

use super::{PlanStep, StepReason, TaskExplanation};
use crate::cache::CacheState;
use crate::names::JobGroup;
use crate::plan_layout::PlanLayout;
use crate::prepared_request::PreparedRequest;
use crate::selected_tasks::SelectedTasks;
use crate::shard_plan::PlannedTask;
use crate::task::{TaskKey, TurboTask};

/// What explanations are drawn from.
pub(crate) struct TaskExplainer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p PreparedRequest<'a>,
    /// Selection's verdicts.
    pub(crate) selected: &'p SelectedTasks,
    /// The layout of the tasks that stay.
    pub(crate) layout: &'p PlanLayout,
    /// Positions of the tasks `defer-to` left out.
    pub(crate) left: &'p [usize],
}

impl TaskExplainer<'_, '_> {
    /// Explains each task of the `explain` input, in the order given.
    pub(crate) fn explain_all(&self) -> Vec<TaskExplanation> {
        let asked = self.prepared.request.explain.iter();
        asked.map(|task| self.explain_task(task)).collect()
    }

    /// Reasons for one task.
    fn explain_task(&self, id: &TaskKey) -> TaskExplanation {
        let tasks = self.prepared.tasks.iter().enumerate();
        let found = tasks.into_iter().find(|(_, (own, _))| own == id);
        let text = "not in the task graph".to_owned();
        let absent = StepReason::new(PlanStep::Select, text);
        let reasons = found.map_or_else(
            || vec![absent],
            |(at, (_, task))| self.node_reasons(at, id, task),
        );
        TaskExplanation {
            task: id.clone(),
            reasons,
        }
    }

    /// The reasons for a task in the graph.
    fn node_reasons(
        &self,
        at: usize,
        id: &TaskKey,
        task: &TurboTask,
    ) -> Vec<StepReason> {
        let text = self.selection_text(at, task);
        let selected = StepReason::new(PlanStep::Select, text);
        if self.left.contains(&at) {
            let text = "left out: the other run runs this id and hash";
            let deferred = StepReason::new(PlanStep::Deferred, text.to_owned());
            vec![selected, deferred]
        } else {
            let planned = (self.layout.tasks.iter())
                .find(|task| task.id == *id)
                .into_iter()
                .flat_map(|task| self.placed_reasons(task));
            std::iter::once(selected).chain(planned).collect()
        }
    }

    /// The reasons for a task that was planned and placed.
    fn placed_reasons(&self, planned: &PlannedTask) -> Vec<StepReason> {
        let join = |items: Vec<String>| items.join(", ");
        let tags = join(planned.tags.iter().map(ToString::to_string).collect());
        let needs =
            join(planned.needs.iter().map(ToString::to_string).collect());
        let unit = self.layout.units.get(planned.unit.0);
        let tasks = unit.into_iter().flat_map(|unit| &unit.tasks);
        let with = join(tasks.map(ToString::to_string).collect());
        let pools = unit
            .map(|unit| self.pool_names_text(&unit.eligible))
            .unwrap_or_default();
        [
            (PlanStep::Needs, format!("tags {tags}; needs {needs}")),
            (PlanStep::Weigh, planned.weight.describe_weight()),
            (
                PlanStep::Unit,
                format!("unit {} with {with}", planned.unit.0),
            ),
            (PlanStep::Eligible, format!("eligible pools: {pools}")),
            (PlanStep::Runners, self.runners_text(&planned.shard.group)),
            (
                PlanStep::Placed,
                format!("placed in shard {}", planned.shard),
            ),
        ]
        .into_iter()
        .map(|(step, text)| StepReason::new(step, text))
        .collect()
    }

    /// Why selection kept or dropped the task.
    fn selection_text(&self, at: usize, task: &TurboTask) -> String {
        let hash = task.hash.as_ref();
        let hash = hash.map_or("no hash".to_owned(), ToString::to_string);
        let cache = match self.prepared.task_cache_state(task) {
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

    /// Pool names for positions.
    fn pool_names_text(&self, eligible: &BTreeSet<usize>) -> String {
        let pools = &self.prepared.request.pools;
        let listed = eligible.iter().filter_map(|at| pools.get(*at));
        let names: Vec<String> =
            listed.map(|pool| pool.name.to_string()).collect();
        names.join(" ")
    }

    /// How many runners the group's classes took.
    fn runners_text(&self, group: &JobGroup) -> String {
        let layout = self.layout;
        let took = layout.placed.took_runners(&layout.classes, group);
        let wanted = &layout.placed.wanted;
        let wanted = wanted.get(group).map_or(0, |count| count.0);
        format!("group {group} took {took} runners, of {wanted} wanted")
    }
}

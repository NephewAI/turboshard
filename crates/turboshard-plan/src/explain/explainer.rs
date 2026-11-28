//! The explainer: a reason at each step for one task.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::{PlanStep, StepReason, TaskExplanation};
use crate::cache::CacheState;
use crate::graph::GraphNode;
use crate::layout::PlanLayout;
use crate::names::JobGroup;
use crate::plan::PlannedTask;
use crate::prepared::PreparedRequest;
use crate::select::SelectedTasks;
use crate::task::TaskKey;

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
        let nodes = self.prepared.graph.nodes.iter().enumerate();
        let found = nodes.into_iter().find(|(_, node)| node.id == id);
        let text = "not in the task graph".to_owned();
        let absent = StepReason::new(PlanStep::Select, text);
        let reasons = found.map_or_else(
            || vec![absent],
            |(at, node)| self.node_reasons(at, node),
        );
        TaskExplanation {
            task: id.clone(),
            reasons,
        }
    }

    /// The reasons for a task in the graph.
    fn node_reasons(&self, at: usize, node: &GraphNode<'_>) -> Vec<StepReason> {
        let selected =
            StepReason::new(PlanStep::Select, self.selection_text(at, node));
        if self.left.contains(&at) {
            let text = "left out: the other run runs this id and hash";
            let deferred = StepReason::new(PlanStep::Deferred, text.to_owned());
            vec![selected, deferred]
        } else {
            let planned = (self.layout.tasks.iter())
                .find(|task| task.id == *node.id)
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
    fn selection_text(&self, at: usize, node: &GraphNode<'_>) -> String {
        let hash = node.task.hash.as_ref();
        let hash = hash.map_or("no hash".to_owned(), ToString::to_string);
        let cache = match node.standing {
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
        let names = listed.fold(String::new(), |mut names, pool| {
            let _ = write!(names, "{} ", pool.name);
            names
        });
        names.trim_end().to_owned()
    }

    /// How many runners the group's classes took.
    fn runners_text(&self, group: &JobGroup) -> String {
        let took = self.layout.placed.runners_per_group();
        let took = took.get(group).map_or(0, |count| count.0);
        let wanted = self.layout.placed.wanted_runners();
        let wanted = wanted.get(group).map_or(0, |count| count.0);
        format!("group {group} took {took} runners, of {wanted} wanted")
    }
}

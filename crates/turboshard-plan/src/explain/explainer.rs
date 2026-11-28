//! The explainer: a reason at each step for one task.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::{Explanation, Reason, Step};
use crate::cache::CacheState;
use crate::graph::Node;
use crate::layout::Layout;
use crate::names::JobGroup;
use crate::plan::PlannedTask;
use crate::prepared::Prepared;
use crate::select::Selected;
use crate::task::TaskKey;

/// What explanations are drawn from.
pub(crate) struct Explainer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p Prepared<'a>,
    /// Selection's verdicts.
    pub(crate) selected: &'p Selected,
    /// The layout of the tasks that stay.
    pub(crate) layout: &'p Layout,
    /// Positions of the tasks `defer-to` left out.
    pub(crate) left: &'p [usize],
}

impl Explainer<'_, '_> {
    /// Explains each task of the `explain` input, in the order given.
    pub(crate) fn all(&self) -> Vec<Explanation> {
        let asked = self.prepared.request.explain.iter();
        asked.map(|task| self.one(task)).collect()
    }

    /// Reasons for one task.
    fn one(&self, id: &TaskKey) -> Explanation {
        let nodes = self.prepared.graph.nodes.iter().enumerate();
        let found = nodes.into_iter().find(|(_, node)| node.id == id);
        let absent =
            Reason::new(Step::Select, "not in the task graph".to_owned());
        let reasons = found
            .map_or_else(|| vec![absent], |(at, node)| self.reasons(at, node));
        Explanation {
            task: id.clone(),
            reasons,
        }
    }

    /// The reasons for a task in the graph.
    fn reasons(&self, at: usize, node: &Node<'_>) -> Vec<Reason> {
        let selected = Reason::new(Step::Select, self.selection(at, node));
        if self.left.contains(&at) {
            let text = "left out: the other run runs this id and hash";
            vec![selected, Reason::new(Step::Deferred, text.to_owned())]
        } else {
            let planned = (self.layout.tasks.iter())
                .find(|task| task.id == *node.id)
                .into_iter()
                .flat_map(|task| self.placed(task));
            std::iter::once(selected).chain(planned).collect()
        }
    }

    /// The reasons for a task that was planned and placed.
    fn placed(&self, planned: &PlannedTask) -> Vec<Reason> {
        let join = |items: Vec<String>| items.join(", ");
        let tags = join(planned.tags.iter().map(ToString::to_string).collect());
        let needs =
            join(planned.needs.iter().map(ToString::to_string).collect());
        let unit = self.layout.units.get(planned.unit.0);
        let tasks = unit.into_iter().flat_map(|unit| &unit.tasks);
        let with = join(tasks.map(ToString::to_string).collect());
        let pools = unit
            .map(|unit| self.pools(&unit.eligible))
            .unwrap_or_default();
        vec![
            Reason::new(Step::Needs, format!("tags {tags}; needs {needs}")),
            Reason::new(Step::Weigh, planned.weight.describe()),
            Reason::new(
                Step::Unit,
                format!("unit {} with {with}", planned.unit.0),
            ),
            Reason::new(Step::Eligible, format!("eligible pools: {pools}")),
            Reason::new(Step::Runners, self.runners(&planned.shard.group)),
            Reason::new(
                Step::Placed,
                format!("placed in shard {}", planned.shard),
            ),
        ]
    }

    /// Why selection kept or dropped the task.
    fn selection(&self, at: usize, node: &Node<'_>) -> String {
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
            Some((_, verdict)) if verdict.kept() => {
                format!("kept ({verdict:?})")
            }
            Some((_, verdict)) => format!("dropped ({verdict:?})"),
        };
        format!("hash {hash}, cache {cache}; {what}")
    }

    /// Pool names for positions.
    fn pools(&self, eligible: &BTreeSet<usize>) -> String {
        let pools = &self.prepared.request.pools;
        let listed = eligible.iter().filter_map(|at| pools.get(*at));
        let names = listed.fold(String::new(), |mut names, pool| {
            let _ = write!(names, "{} ", pool.name);
            names
        });
        names.trim_end().to_owned()
    }

    /// How many runners the group's classes took.
    fn runners(&self, group: &JobGroup) -> String {
        let took = self.layout.placed.runners_per_group();
        let took = took.get(group).map_or(0, |count| count.0);
        let wanted = self.layout.placed.wanted();
        let wanted = wanted.get(group).map_or(0, |count| count.0);
        format!("group {group} took {took} runners, of {wanted} wanted")
    }
}

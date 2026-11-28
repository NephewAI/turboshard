//! Selection: which listed, scripted tasks the run plans.

mod verdict;

use std::collections::BTreeSet;

use crate::cache::CacheForce;
use crate::graph::{GraphNode, TaskGraph};
use crate::request::PlanRequest;
use crate::selection::SelectRun;
use crate::task::{AffectedScope, CachePolicy, ListingStatus, ScriptPresence};

pub use verdict::TaskVerdict;

/// What selection decided.
pub(crate) struct SelectedTasks {
    /// Each planned task's verdict.
    pub(crate) verdicts: Vec<(usize, TaskVerdict)>,
    /// Positions of the tasks that stay, sorted by id.
    pub(crate) kept: Vec<usize>,
}

/// Selection over one request's graph.
pub(crate) struct TaskSelector<'g, 'a> {
    /// The graph.
    graph: &'g TaskGraph<'a>,
    /// The request's rules.
    request: &'a PlanRequest,
}

impl<'g, 'a> TaskSelector<'g, 'a> {
    /// A selector for the request's graph.
    pub(crate) fn new(
        graph: &'g TaskGraph<'a>,
        request: &'a PlanRequest,
    ) -> Self {
        Self { graph, request }
    }

    /// Scripted tasks reached from the listed ones through scriptless ones.
    pub(crate) fn planned_positions(&self) -> BTreeSet<usize> {
        let listed = self.graph.nodes.iter().enumerate();
        let mut stack: Vec<usize> = listed
            .filter(|(_, node)| node.task.listing == ListingStatus::Listed)
            .map(|(at, _)| at)
            .collect();
        let mut seen = BTreeSet::new();
        let mut planned = BTreeSet::new();
        while let Some(at) = stack.pop() {
            let node = self.graph.node_at(at).filter(|_| seen.insert(at));
            match node.map(|node| (node, node.task.script)) {
                Some((_, ScriptPresence::Present)) => {
                    planned.insert(at);
                }
                Some((node, ScriptPresence::Absent)) => {
                    stack.extend(&node.deps);
                }
                None => {}
            }
        }
        planned
    }

    /// The verdict for one planned task, before sampling.
    fn judge_task(&self, node: &GraphNode<'_>) -> TaskVerdict {
        let selection = &self.request.selection;
        let affected = node.task.scope == AffectedScope::Affected;
        let uncached = node.task.cacheable == CachePolicy::Uncached;
        if self.request.force == CacheForce::On {
            TaskVerdict::Forced
        } else if uncached && selection.run != SelectRun::All {
            TaskVerdict::from_uncached_rule(selection.uncacheable, affected)
        } else {
            TaskVerdict::from_run_rule(selection.run, affected, node.standing)
        }
    }

    /// Plans, judges and samples, in the order of the tasks' ids.
    pub(crate) fn select_tasks(&self) -> SelectedTasks {
        let every = self.request.sample.step_size();
        let verdicts: Vec<(usize, TaskVerdict)> = self
            .planned_positions()
            .iter()
            .filter_map(|at| {
                Some((*at, self.judge_task(self.graph.node_at(*at)?)))
            })
            .scan(0usize, |candidates, (at, verdict)| {
                let counted = verdict.is_kept();
                let skipped = counted && *candidates % every != 0;
                *candidates = candidates.saturating_add(usize::from(counted));
                Some((
                    at,
                    if skipped {
                        TaskVerdict::SampledOut
                    } else {
                        verdict
                    },
                ))
            })
            .collect();
        let kept = verdicts.iter().filter(|(_, verdict)| verdict.is_kept());
        SelectedTasks {
            kept: kept.map(|(at, _)| *at).collect(),
            verdicts,
        }
    }
}

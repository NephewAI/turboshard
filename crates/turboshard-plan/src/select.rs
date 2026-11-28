//! Selection: which listed, scripted tasks the run plans.

mod verdict;

use std::collections::BTreeSet;

use crate::cache::Force;
use crate::graph::{Graph, Node};
use crate::request::PlanRequest;
use crate::selection::SelectRun;
use crate::task::{Cacheable, Listing, Scope, Script};

pub use verdict::Verdict;

/// What selection decided.
pub(crate) struct Selected {
    /// Each planned task's verdict.
    pub(crate) verdicts: Vec<(usize, Verdict)>,
    /// Positions of the tasks that stay, sorted by id.
    pub(crate) kept: Vec<usize>,
}

/// Selection over one request's graph.
pub(crate) struct Selector<'g, 'a> {
    /// The graph.
    graph: &'g Graph<'a>,
    /// The request's rules.
    request: &'a PlanRequest,
}

impl<'g, 'a> Selector<'g, 'a> {
    /// A selector for the request's graph.
    pub(crate) fn new(graph: &'g Graph<'a>, request: &'a PlanRequest) -> Self {
        Self { graph, request }
    }

    /// Scripted tasks reached from the listed ones through scriptless ones.
    pub(crate) fn planned(&self) -> BTreeSet<usize> {
        let listed = self.graph.nodes.iter().enumerate();
        let mut stack: Vec<usize> = listed
            .filter(|(_, node)| node.task.listing == Listing::Listed)
            .map(|(at, _)| at)
            .collect();
        let mut seen = BTreeSet::new();
        let mut planned = BTreeSet::new();
        while let Some(at) = stack.pop() {
            let node = self.graph.node(at).filter(|_| seen.insert(at));
            match node.map(|node| (node, node.task.script)) {
                Some((_, Script::Present)) => {
                    planned.insert(at);
                }
                Some((node, Script::Absent)) => stack.extend(&node.deps),
                None => {}
            }
        }
        planned
    }

    /// The verdict for one planned task, before sampling.
    fn verdict(&self, node: &Node<'_>) -> Verdict {
        let selection = &self.request.selection;
        let affected = node.task.scope == Scope::Affected;
        let uncached = node.task.cacheable == Cacheable::Uncached;
        if self.request.force == Force::On {
            Verdict::Forced
        } else if uncached && selection.run != SelectRun::All {
            Verdict::of_uncached(selection.uncacheable, affected)
        } else {
            Verdict::of_run(selection.run, affected, node.standing)
        }
    }

    /// Plans, judges and samples, in the order of the tasks' ids.
    pub(crate) fn run(&self) -> Selected {
        let every = self.request.sample.step();
        let verdicts: Vec<(usize, Verdict)> = self
            .planned()
            .iter()
            .filter_map(|at| Some((*at, self.verdict(self.graph.node(*at)?))))
            .scan(0usize, |candidates, (at, verdict)| {
                let counted = verdict.kept();
                let skipped = counted && *candidates % every != 0;
                *candidates = candidates.saturating_add(usize::from(counted));
                Some((
                    at,
                    if skipped {
                        Verdict::SampledOut
                    } else {
                        verdict
                    },
                ))
            })
            .collect();
        let kept = verdicts.iter().filter(|(_, verdict)| verdict.kept());
        Selected {
            kept: kept.map(|(at, _)| *at).collect(),
            verdicts,
        }
    }
}

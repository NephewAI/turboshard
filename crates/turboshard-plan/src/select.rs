//! Selection: which listed, scripted tasks the run plans.

use std::collections::BTreeSet;

use crate::cache::{CacheState, Force};
use crate::graph::{Graph, Node};
use crate::request::PlanRequest;
use crate::selection::{SelectRun, Uncacheable};
use crate::task::{Cacheable, Listing, Scope, Script};

/// Why a planned task stays or goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Kept: it missed the cache.
    Missed,
    /// Kept: it is in the affected scope.
    Affected,
    /// Kept: the run takes everything.
    Everything,
    /// Kept: the run is forced.
    Forced,
    /// Kept: a `cache: false` task the rules keep.
    Uncached,
    /// Dropped: it hit the cache.
    Hit,
    /// Dropped: it isn't affected.
    Unaffected,
    /// Dropped: `uncacheable: never`.
    NeverUncached,
    /// Dropped: `sample` skipped it.
    SampledOut,
}

impl Verdict {
    /// Whether the task stays.
    #[must_use]
    pub fn kept(self) -> bool {
        match self {
            Self::Missed
            | Self::Affected
            | Self::Everything
            | Self::Forced
            | Self::Uncached => true,
            Self::Hit
            | Self::Unaffected
            | Self::NeverUncached
            | Self::SampledOut => false,
        }
    }
}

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

    /// Scripted tasks reached from the listed tasks through scriptless ones only.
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
            return Verdict::Forced;
        }
        if uncached && selection.run != SelectRun::All {
            return Self::uncached(selection.uncacheable, affected);
        }
        match selection.run {
            SelectRun::All => Verdict::Everything,
            SelectRun::Affected if affected => Verdict::Affected,
            SelectRun::Affected => Verdict::Unaffected,
            SelectRun::Misses if node.standing == CacheState::Hit => {
                Verdict::Hit
            }
            SelectRun::Misses => Verdict::Missed,
        }
    }

    /// The `cache: false` rule.
    fn uncached(rule: Uncacheable, affected: bool) -> Verdict {
        match (rule, affected) {
            (Uncacheable::Never, _) => Verdict::NeverUncached,
            (Uncacheable::Affected, false) => Verdict::Unaffected,
            (Uncacheable::Affected, true) | (Uncacheable::Always, _) => {
                Verdict::Uncached
            }
        }
    }

    /// Plans, judges and samples.
    pub(crate) fn run(&self) -> Selected {
        let mut ordered: Vec<(usize, Verdict)> = self
            .planned()
            .iter()
            .filter_map(|at| Some((*at, self.verdict(self.graph.node(*at)?))))
            .collect();
        ordered.sort_by(|(a, _), (b, _)| self.key(*a).cmp(&self.key(*b)));
        let every = usize::try_from(self.request.sample.0).unwrap_or(1).max(1);
        let mut candidates = 0usize;
        let mut kept = Vec::new();
        let mut verdicts = Vec::with_capacity(ordered.len());
        for (at, verdict) in ordered {
            let mut verdict = verdict;
            if verdict.kept() {
                if candidates.checked_rem(every) != Some(0) {
                    verdict = Verdict::SampledOut;
                }
                candidates = candidates.saturating_add(1);
            }
            if verdict.kept() {
                kept.push(at);
            }
            verdicts.push((at, verdict));
        }
        Selected { verdicts, kept }
    }

    /// The id a position sorts by.
    fn key(&self, at: usize) -> Option<&crate::task::TaskKey> {
        self.graph.node(at).map(|node| node.id)
    }
}

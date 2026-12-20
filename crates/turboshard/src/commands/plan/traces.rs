//! The plan's use of recorded traces: finding the tasks whose trace still
//! holds, and reporting what they would skip or skip.

mod missed;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use turboshard_plan::{
    CacheState, ShardPlan, TaskHash, TraceMatches, TraceSkip,
};
use turboshard_turbo::{
    GitHead, LoadedGraph, Trace, TraceFinder, TraceFindings,
};

use self::missed::MissedTasks;
use crate::commands::stored::{PlanCache, TraceStore};
use crate::environment::ProcessEnvironment;
use crate::logging::PHASE_TARGET;

/// # Trace Outcome
///
/// What the stored traces say about the tasks of this plan, and what the plan
/// is asked to do with it.
#[derive(Debug, Clone, Default)]
pub(super) struct TraceOutcome {
    /// What the plan does with matching traces.
    mode: TraceSkip,
    /// The judgement of each missed task.
    findings: TraceFindings,
}

impl TraceOutcome {
    /// Judges the stored traces against the commit checked out at `root`. A
    /// repository git cannot read matches nothing.
    pub(super) fn find_matches(
        mode: TraceSkip,
        root: &Path,
        graph: &LoadedGraph,
        cache: &BTreeMap<TaskHash, CacheState>,
        candidates: &[Trace],
    ) -> Self {
        if !mode.is_reading() {
            return Self::default();
        }
        let head = GitHead::read_index(root)
            .inspect_err(|error| {
                tracing::warn!("traces: couldn't read the checkout: {error}");
            })
            .ok();
        let missed = MissedTasks::list_missed(graph, cache);
        let findings =
            head.map_or_else(
                || missed.find_nothing(),
                |head| {
                    TraceFinder::open_finder(&head, &graph.packages)
                        .find_traces(&graph.graph.tasks, &missed.0, candidates)
                },
            );
        Self { mode, findings }
    }

    /// Gives the planner's view of the matches.
    pub(super) fn to_matches(&self) -> TraceMatches {
        TraceMatches {
            mode: self.mode,
            matched: self.findings.matched.keys().cloned().collect(),
        }
    }

    /// Lists the traces to carry into this run: those of the tasks the plan
    /// leaves out because they matched, and of the tasks that hit the cache
    /// at the hash they were recorded at.
    pub(super) fn list_carried(&self, plan: &ShardPlan) -> Vec<Trace> {
        let skipped = plan.traced.iter().filter(|_| self.mode == TraceSkip::On);
        let matched = skipped
            .filter_map(|task| self.findings.matched.get(&task.id).cloned());
        matched
            .chain(self.findings.refreshed.iter().cloned())
            .collect()
    }

    /// Logs what the traces skip or would skip and why the other missed tasks
    /// run, then stores the traces the run carries forward, best effort.
    pub(super) async fn report_and_carry(
        &self,
        plan: &ShardPlan,
        cache: &PlanCache,
        environment: &ProcessEnvironment,
    ) {
        self.describe_summary(plan)
            .iter()
            .for_each(|line| tracing::info!(target: PHASE_TARGET, "{line}"));
        let carried = self.list_carried(plan);
        if carried.is_empty() {
            return;
        }
        let run = &environment.guaranteed;
        TraceStore::new(cache.clone(), run.repository.clone())
            .carry_traces((run.run_id, run.run_attempt), carried)
            .await
            .inspect_err(|error| {
                tracing::warn!("couldn't carry the traces forward: {error:#}");
            })
            .ok();
    }

    /// Words what the traces skip or would skip, and why the other missed
    /// tasks run; nothing when the plan reads no traces.
    fn describe_summary(&self, plan: &ShardPlan) -> Vec<String> {
        if !self.mode.is_reading() {
            return Vec::new();
        }
        let saved: Duration = plan.traced.iter().map(|task| task.weight).sum();
        let kept: Duration =
            plan.tasks.iter().map(|task| task.weight.duration).sum();
        let planned = match self.mode {
            TraceSkip::On => kept.saturating_add(saved),
            TraceSkip::Off | TraceSkip::Shadow => kept,
        };
        let verb = match self.mode {
            TraceSkip::On => "skipped",
            TraceSkip::Off | TraceSkip::Shadow => "would skip",
        };
        let total = format!(
            "traces: {verb} {} of {} missed tasks ({} s of {} s planned)",
            plan.traced.len(),
            self.findings.count_considered(),
            saved.as_secs(),
            planned.as_secs(),
        );
        let misses: Vec<String> = self
            .findings
            .count_misses()
            .into_iter()
            .map(|(kind, count)| format!("{kind} {count}"))
            .collect();
        let why = (!misses.is_empty())
            .then(|| format!("traces: misses: {}", misses.join(", ")));
        std::iter::once(total).chain(why).collect()
    }
}

#[cfg(test)]
mod traces_tests;

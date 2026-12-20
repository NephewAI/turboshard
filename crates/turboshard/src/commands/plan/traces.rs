//! The plan's use of recorded traces: finding the tasks whose trace still
//! holds, and reporting what they would skip or skip.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use turboshard_plan::{
    CacheState, CachePolicy, ScriptPresence, ShardPlan, TaskKey, TraceMatches,
    TraceSkip,
};
use turboshard_turbo::{
    GitHead, LoadedGraph, MissKind, Trace, TraceFinder, TraceFindings,
};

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
        cache: &BTreeMap<turboshard_plan::TaskHash, CacheState>,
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
        let missed: BTreeSet<TaskKey> = graph
            .graph
            .tasks
            .iter()
            .filter(|(_, task)| {
                task.script == ScriptPresence::Present
                    && task.cacheable == CachePolicy::Cached
                    && task
                        .hash
                        .as_ref()
                        .and_then(|hash| cache.get(hash))
                        != Some(&CacheState::Hit)
            })
            .map(|(key, _)| key.clone())
            .collect();
        let findings = head.map(|head| {
            TraceFinder::open_finder(&head, &graph.packages).find_traces(
                &graph.graph.tasks,
                &missed,
                candidates,
            )
        });
        Self {
            mode,
            findings: findings.unwrap_or_else(|| TraceFindings {
                missed: missed
                    .into_iter()
                    .map(|key| (key, MissKind::NoCandidate))
                    .collect(),
                ..TraceFindings::default()
            }),
        }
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

    /// Logs what the traces skip or would skip, and why the other missed tasks
    /// run.
    pub(super) fn log_summary(&self, plan: &ShardPlan) {
        if !self.mode.is_reading() {
            return;
        }
        let saved: Duration = plan.traced.iter().map(|task| task.weight).sum();
        let kept: Duration = plan.tasks.iter().map(|task| task.weight.duration).sum();
        let planned = match self.mode {
            TraceSkip::On => kept.saturating_add(saved),
            TraceSkip::Off | TraceSkip::Shadow => kept,
        };
        let verb = match self.mode {
            TraceSkip::On => "skipped",
            TraceSkip::Off | TraceSkip::Shadow => "would skip",
        };
        tracing::info!(
            target: PHASE_TARGET,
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
        if !misses.is_empty() {
            tracing::info!(target: PHASE_TARGET, "traces: misses: {}", misses.join(", "));
        }
    }
}

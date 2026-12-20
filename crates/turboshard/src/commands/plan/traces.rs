//! The plan's use of recorded traces: finding the tasks whose trace still
//! holds, and reporting what they would skip or skip.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use turboshard_plan::{
    CachePolicy, CacheState, ScriptPresence, ShardPlan, TaskHash, TaskKey,
    TraceMatches, TraceSkip, TurboTask,
};
use turboshard_turbo::{
    GitHead, LoadedGraph, MissKind, Trace, TraceFinder, TraceFindings,
};

use crate::commands::stored::{PlanCache, TraceStore};
use crate::environment::ProcessEnvironment;
use crate::logging::PHASE_TARGET;

/// The tasks that run a script, are cacheable and missed turbo's cache.
struct MissedTasks(BTreeSet<TaskKey>);

impl MissedTasks {
    /// Lists the graph's tasks whose hash the cache does not hold.
    fn list_missed(
        graph: &LoadedGraph,
        cache: &BTreeMap<TaskHash, CacheState>,
    ) -> Self {
        let held = |task: &TurboTask| {
            task.hash.as_ref().and_then(|hash| cache.get(hash))
                == Some(&CacheState::Hit)
        };
        Self(
            graph
                .graph
                .tasks
                .iter()
                .filter(|(_, task)| {
                    task.script == ScriptPresence::Present
                        && task.cacheable == CachePolicy::Cached
                        && !held(task)
                })
                .map(|(key, _)| key.clone())
                .collect(),
        )
    }

    /// Gives the findings of a plan that could not read the checkout: every
    /// missed task has no candidate.
    fn find_nothing(&self) -> TraceFindings {
        TraceFindings {
            missed: self
                .0
                .iter()
                .map(|key| (key.clone(), MissKind::NoCandidate))
                .collect(),
            ..TraceFindings::default()
        }
    }
}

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
        let findings = head.map_or_else(
            || missed.find_nothing(),
            |head| {
                TraceFinder::open_finder(&head, &graph.packages).find_traces(
                    &graph.graph.tasks,
                    &missed.0,
                    candidates,
                )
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
        let kept: Duration = plan.tasks.iter().map(|task| task.weight.duration).sum();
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

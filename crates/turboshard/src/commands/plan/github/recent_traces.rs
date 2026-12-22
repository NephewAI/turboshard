//! The recent runs' traces the plan reads: which store, which runs and how.

use std::future::Future;

use turboshard_plan::TraceSkip;
use turboshard_turbo::{GitHead, TraceFinder, TraceFindings, TraceJudging};

use super::FoundRecentPlan;
use super::cache_lookups::OpenCaches;
use crate::commands::plan::phase_timer::PhaseTimer;
use crate::commands::stored::{RecentShards, TraceStore};
use crate::environment::ProcessEnvironment;

impl OpenCaches {
    /// Opens the store the plan reads recent traces from, or `None` when it
    /// reads none or the run has no plan cache.
    pub(super) fn open_trace_store(
        &self,
        mode: TraceSkip,
        environment: &ProcessEnvironment,
    ) -> Option<TraceStore> {
        let cache = self.plans.clone().filter(|_| mode.is_reading())?;
        Some(TraceStore::new(
            cache,
            environment.guaranteed.repository.clone(),
        ))
    }
}

/// How many of the newest recent runs the plan reads trace bundles from.
const TRACE_RUNS: usize = 3;

/// Reads the traces of the newest recent runs and judges them, or judges none
/// when the plan is not asked to read traces.
pub(super) async fn read_recent_traces(
    store: Option<&TraceStore>,
    recent: &[FoundRecentPlan],
    judging: impl Future<Output = TraceJudging<GitHead>>,
) -> TraceFindings {
    let Some(store) = store else {
        return TraceFinder::open_finder(&judging.await).finish_findings();
    };
    let runs: Vec<RecentShards> = recent
        .iter()
        .take(TRACE_RUNS)
        .map(|found| RecentShards {
            run: found.run.run,
            attempt: found.run.attempt,
            shards: found
                .plan
                .shards
                .iter()
                .map(|entry| entry.name.clone())
                .collect(),
        })
        .collect();
    PhaseTimer::time_future(
        "read and matched the recent traces",
        store.read_recent_traces(&runs, judging),
    )
    .await
}

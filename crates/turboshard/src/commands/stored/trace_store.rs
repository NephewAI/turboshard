//! Uploads the traces a shard recorded, and reads a task's candidate traces
//! back, through the cache that holds the run's plan.

use std::path::PathBuf;

use futures::{StreamExt as _, TryStreamExt as _};
use turboshard_plan::{PlanStore, RunAttempt, RunId, TaskKey};
use turboshard_turbo::{RecordedTrace, Trace, TraceKey, WeakKey};

use super::plan_caches::PlanCache;
use crate::environment::ProcessEnvironment;

/// How many traces a weak key keeps as candidates, newest first.
const CANDIDATE_LIMIT: usize = 5;

/// # Upload Tally
///
/// What became of the traces a shard offered to the cache.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UploadTally {
    /// The traces the cache now holds.
    pub(crate) stored: usize,
    /// The traces with a hazard or no weak key, which stay out of the cache.
    pub(crate) held_back: usize,
    /// The traces the cache refused.
    pub(crate) failed: usize,
}

/// What became of one trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UploadOutcome {
    /// The cache holds it.
    Stored,
    /// It has a hazard, or no weak key.
    HeldBack,
    /// The cache refused it.
    Failed,
}

impl std::fmt::Display for UploadTally {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "traces: {} stored, {} held back, {} failed",
            self.stored, self.held_back, self.failed
        )
    }
}

impl UploadTally {
    /// Counts one more trace with `outcome`.
    const fn count(self, outcome: UploadOutcome) -> Self {
        match outcome {
            UploadOutcome::Stored => Self {
                stored: self.stored.saturating_add(1),
                ..self
            },
            UploadOutcome::HeldBack => Self {
                held_back: self.held_back.saturating_add(1),
                ..self
            },
            UploadOutcome::Failed => Self {
                failed: self.failed.saturating_add(1),
                ..self
            },
        }
    }
}

/// # Trace Store
///
/// The cache that holds a run's plan, used as the store of task traces. A trace
/// is stored under its task, its weak key and the run attempt that recorded it,
/// so a later run finds the candidates of a task by probing the runs it knows,
/// newest first.
#[derive(Debug, Clone)]
pub struct TraceStore {
    /// The cache that holds the entries.
    cache: PlanCache,
    /// The repository in `owner/name` form.
    repository: String,
}

/// Builds the key a recorded trace is stored under, or `None` when its identity
/// has no weak key.
fn build_trace_key(repository: &str, trace: &Trace) -> Option<TraceKey> {
    let identity = &trace.identity;
    identity.weak_key.clone().map(|weak| TraceKey {
        repository: repository.to_owned(),
        task: identity.task.clone(),
        weak,
        run: identity.run,
        attempt: identity.attempt,
    })
}

impl TraceStore {
    /// Stores traces and reads them back in `cache`, for `repository`.
    pub(crate) const fn new(cache: PlanCache, repository: String) -> Self {
        Self { cache, repository }
    }

    /// Stores every trace of `traces` that has no hazard, under its key, and
    /// waits until the cache holds them. A trace the cache refuses is logged
    /// and counted, not retried.
    pub(crate) async fn upload_traces(&self, traces: &[RecordedTrace]) -> UploadTally {
        let tally = futures::stream::iter(traces)
            .then(|recorded| self.upload_trace(recorded))
            .fold(UploadTally::default(), |tally, outcome| {
                std::future::ready(tally.count(outcome))
            })
            .await;
        self.cache.finish_uploads().await.map_or_else(
            |error| {
                tracing::warn!("the cache did not finish storing the traces: {error:#}");
                UploadTally {
                    stored: 0,
                    failed: tally.stored.saturating_add(tally.failed),
                    ..tally
                }
            },
            |()| tally,
        )
    }

    /// Stores one trace unless it has a hazard.
    async fn upload_trace(&self, recorded: &RecordedTrace) -> UploadOutcome {
        let task = &recorded.trace.identity.task;
        let key = build_trace_key(&self.repository, &recorded.trace)
            .filter(|_| recorded.is_uploadable());
        let Some(key) = key else {
            tracing::info!("trace of {task} held back: {:?}", recorded.hazards);
            return UploadOutcome::HeldBack;
        };
        let put = self.cache.put_trace(&key, &recorded.trace).await;
        put.map_or_else(
            |error| {
                tracing::warn!("couldn't store the trace of {task}: {error:#}");
                UploadOutcome::Failed
            },
            |()| UploadOutcome::Stored,
        )
    }

    /// # Read Candidate Traces
    ///
    /// Reads the candidate traces of one task: those a run in `recent`, newest
    /// first, stored under `weak`, up to five. A run that stored none is
    /// skipped.
    pub async fn read_candidates(
        &self,
        task: &TaskKey,
        weak: &WeakKey,
        recent: &[(RunId, RunAttempt)],
    ) -> eyre::Result<Vec<Trace>> {
        futures::stream::iter(recent)
            .then(|(run, attempt)| async move {
                let key = TraceKey {
                    repository: self.repository.clone(),
                    task: task.clone(),
                    weak: weak.clone(),
                    run: *run,
                    attempt: *attempt,
                };
                self.cache.read_trace(&key).await
            })
            .try_filter_map(|found| std::future::ready(Ok(found)))
            .take(CANDIDATE_LIMIT)
            .try_collect()
            .await
    }
}

impl ProcessEnvironment {
    /// # Open Trace Store
    ///
    /// Opens the cache that `store` names, which a shard's routed entry gives,
    /// as the run's trace store; `staging` is where the turbo remote cache
    /// stages its files.
    pub fn open_trace_store(
        &self,
        store: PlanStore,
        staging: PathBuf,
    ) -> eyre::Result<TraceStore> {
        let cache = self.open_plan_cache(store, || Ok(self.connect_cache(staging)?))?;
        Ok(TraceStore::new(cache, self.guaranteed.repository.clone()))
    }

    /// Stores the traces a shard recorded, and logs what became of them. Storing
    /// is best effort: a cache that fails is logged, and nothing else changes.
    pub(crate) async fn store_traces(
        &self,
        store: PlanStore,
        staging: PathBuf,
        traces: &[RecordedTrace],
    ) {
        let stored = match self.open_trace_store(store, staging) {
            Ok(opened) => Ok(opened.upload_traces(traces).await),
            Err(error) => Err(error),
        };
        stored
            .inspect(|tally| tracing::info!("{tally}"))
            .inspect_err(|error| tracing::warn!("couldn't store the traces: {error:#}"))
            .ok();
    }
}

#[cfg(test)]
mod trace_store_tests;

//! Opens the trace store of a shard and stores its traces.

use std::path::PathBuf;

use turboshard_plan::{PlanStore, RunAttempt, RunId, ShardName};
use turboshard_turbo::RecordedTrace;

use super::TraceStore;
use crate::environment::ProcessEnvironment;
use crate::logging::PHASE_TARGET;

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
        let cache =
            self.open_plan_cache(store, || Ok(self.connect_cache(staging)?))?;
        Ok(TraceStore::new(cache, self.guaranteed.repository.clone()))
    }

    /// Stores the traces a shard recorded, and logs what became of them.
    /// Storing is best effort: a cache that fails is logged, and nothing else
    /// changes.
    pub(crate) async fn store_traces(
        &self,
        store: PlanStore,
        staging: PathBuf,
        shard: &ShardName,
        traces: &[RecordedTrace],
    ) {
        let at: (RunId, RunAttempt) =
            (self.guaranteed.run_id, self.guaranteed.run_attempt);
        let stored = match self.open_trace_store(store, staging) {
            Ok(opened) => Ok(opened.upload_traces(at, shard, traces).await),
            Err(error) => Err(error),
        };
        stored
            .inspect(|tally| tracing::info!(target: PHASE_TARGET, "{tally}"))
            .inspect_err(|error| {
                tracing::warn!("couldn't store the traces: {error:#}");
            })
            .ok();
    }
}

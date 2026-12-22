//! Opens the trace store of a shard.

use std::path::PathBuf;

use turboshard_plan::PlanStore;

use super::TraceStore;
use crate::environment::ProcessEnvironment;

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
}

//! Opens the cache that holds a run's plan.

use std::path::PathBuf;

use eyre::{WrapErr as _, eyre};
use turboshard_plan::PlanStore;
use turboshard_turbo::RemoteCache;

use super::PlanCache;
use crate::commands::stored::actions_cache::ActionsPlanCache;
use crate::commands::stored::choice::AvailableStores;
use crate::environment::ProcessEnvironment;

impl ProcessEnvironment {
    /// # Pick Plan Cache
    ///
    /// Opens the cache that the plan job stores its plan in: the turbo remote
    /// cache when `turbo` has a remote store, otherwise the GitHub Actions
    /// cache. It fails when the run has neither. The plan gets a connection of
    /// its own, because turbo stops using one for 30 seconds after three
    /// requests in a row time out or fail.
    pub(crate) fn pick_plan_cache(
        &self,
        turbo: &RemoteCache,
        staging: PathBuf,
    ) -> eyre::Result<(PlanStore, PlanCache)> {
        let available = AvailableStores {
            turbo: turbo.has_remote_store(),
            actions: self.read_actions_cache_credentials().is_some(),
        };
        let store = available.pick_plan_store()?;
        let opened = self.open_plan_cache(store, staging)?;
        Ok((store, opened))
    }

    /// # Open Plan Cache
    ///
    /// Opens `store`, which a shard's routed entry names; `staging` is where
    /// the turbo remote cache stages its files.
    pub(crate) fn open_plan_cache(
        &self,
        store: PlanStore,
        staging: PathBuf,
    ) -> eyre::Result<PlanCache> {
        match store {
            PlanStore::Turbo => self
                .connect_cache(staging)
                .map(PlanCache::Turbo)
                .map_err(eyre::Report::from),
            PlanStore::Actions => self
                .read_actions_cache_credentials()
                .ok_or_else(|| {
                    eyre!(
                        "the step has no Actions cache credentials; only a \
                         JavaScript action's step gets them"
                    )
                })
                .and_then(|credentials| ActionsPlanCache::connect(&credentials))
                .map(PlanCache::Actions),
        }
        .wrap_err_with(|| format!("couldn't open {store}"))
    }
}

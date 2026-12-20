//! The cache that holds a run's plan, and how the plan job and the shard jobs
//! open it.

use eyre::{WrapErr as _, eyre};
use serde::Serialize;
use serde::de::DeserializeOwned;
use turboshard_plan::PlanStore;
use turboshard_turbo::{BundleKey, RemoteCache, RunKey, TraceBundle};

use super::actions_cache::ActionsPlanCache;
use super::choice::AvailableStores;
use crate::environment::ProcessEnvironment;

/// # Plan Cache
///
/// The cache that stores a run's plan: the turbo remote cache or the GitHub
/// Actions cache.
#[derive(Debug, Clone)]
pub(crate) enum PlanCache {
    /// The turbo remote cache.
    Turbo(RemoteCache),
    /// The GitHub Actions cache.
    Actions(ActionsPlanCache),
}

impl PlanCache {
    /// Stores the plan and waits until the cache holds it.
    pub(crate) async fn put_plan<Plan: Serialize + Sync>(
        &self,
        key: &RunKey,
        plan: &Plan,
    ) -> eyre::Result<()> {
        match self {
            Self::Turbo(cache) => {
                cache.put_plan(key, plan).await?;
                Ok(cache.finish_uploads().await?)
            }
            Self::Actions(cache) => cache.put_plan(key, plan).await,
        }
    }

    /// Stores a shard's bundle of traces under its key.
    pub(crate) async fn put_bundle(
        &self,
        key: &BundleKey,
        bundle: &TraceBundle,
    ) -> eyre::Result<()> {
        match self {
            Self::Turbo(cache) => Ok(cache.put_bundle(key, bundle).await?),
            Self::Actions(cache) => cache.put_bundle(key, bundle).await,
        }
    }

    /// Reads the bundle stored under a key; `None` means the cache holds none.
    pub(crate) async fn read_bundle(
        &self,
        key: &BundleKey,
    ) -> eyre::Result<Option<TraceBundle>> {
        match self {
            Self::Turbo(cache) => Ok(cache.read_bundle(key).await?),
            Self::Actions(cache) => cache.read_bundle(key).await,
        }
    }

    /// Waits until the cache holds every upload so far; the Actions cache
    /// holds an entry as soon as its write returns.
    pub(crate) async fn finish_uploads(&self) -> eyre::Result<()> {
        match self {
            Self::Turbo(cache) => Ok(cache.finish_uploads().await?),
            Self::Actions(_) => Ok(()),
        }
    }

    /// Reads the plan that a run attempt stored; `None` means the cache holds
    /// none for it.
    pub(crate) async fn read_plan<Plan: DeserializeOwned>(
        &self,
        key: &RunKey,
    ) -> eyre::Result<Option<Plan>> {
        match self {
            Self::Turbo(cache) => Ok(cache.read_plan(key).await?),
            Self::Actions(cache) => cache.read_plan(key).await,
        }
    }
}

impl ProcessEnvironment {
    /// # Pick Plan Cache
    ///
    /// Opens the cache that the plan job stores its plan in: the turbo remote
    /// cache when `turbo` has a remote store, otherwise the GitHub Actions
    /// cache. It fails when the run has neither.
    pub(crate) fn pick_plan_cache(
        &self,
        turbo: &RemoteCache,
    ) -> eyre::Result<(PlanStore, PlanCache)> {
        let available = AvailableStores {
            turbo: turbo.has_remote_store(),
            actions: self.read_actions_cache_credentials().is_some(),
        };
        let store = available.pick_plan_store()?;
        let opened = self.open_plan_cache(store, || Ok(turbo.clone()))?;
        Ok((store, opened))
    }

    /// # Open Plan Cache
    ///
    /// Opens `store`, which a shard's routed entry names; `turbo` connects the
    /// turbo remote cache when that is the store.
    pub(crate) fn open_plan_cache(
        &self,
        store: PlanStore,
        turbo: impl FnOnce() -> eyre::Result<RemoteCache>,
    ) -> eyre::Result<PlanCache> {
        match store {
            PlanStore::Turbo => turbo().map(PlanCache::Turbo),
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

//! The cache that holds a run's plan and the traces of its shards.

mod environment;

use serde::Serialize;
use serde::de::DeserializeOwned;
use turboshard_turbo::{BundleKey, RemoteCache, RunKey, StoredBundle};

use super::actions_cache::ActionsPlanCache;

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
    /// Queues the plan; `finish_uploads` waits until the cache holds it.
    pub(crate) async fn put_plan<Plan: Serialize + Sync>(
        &self,
        key: &RunKey,
        plan: &Plan,
    ) -> eyre::Result<()> {
        match self {
            Self::Turbo(cache) => Ok(cache.put_plan(key, plan).await?),
            Self::Actions(cache) => cache.put_plan(key, plan).await,
        }
    }

    /// Queues a shard's bundle of traces under its key.
    pub(crate) async fn put_bundle(
        &self,
        key: &BundleKey,
        bundle: &impl Serialize,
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
    ) -> eyre::Result<Option<StoredBundle>> {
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

    /// Tells whether the cache holds the plan of a run attempt. The Actions
    /// cache does once its write returned, so it is not asked.
    pub(crate) async fn has_stored_plan(
        &self,
        key: &RunKey,
    ) -> eyre::Result<bool> {
        match self {
            Self::Turbo(cache) => Ok(cache.has_stored_plan(key).await?),
            Self::Actions(_) => Ok(true),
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

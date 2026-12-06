//! Plans stored in the case's cache team for runs of its repository.

use serde::Serialize;
use serde_json::Value;

use super::Failure;
use super::PlanCase;
use crate::commands::plan::plan_file::store_plan_in_cache;
use tracing_subscriber::filter::LevelFilter;
use crate::logging::LoggingSetup;
use crate::tests::support::{CaptureBuffer, StoppedBlocks};
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::cache::RunKey;
use turboshard_turbo::{RemoteCache, TurboSettings};

/// Whether the cache has already shut down when the plan is stored.
#[derive(Debug, Clone, Copy, bolero_generator::TypeGenerator)]
pub(crate) enum StoreCacheState {
    /// Uploads are accepted.
    Live,
    /// The cache refuses every upload and its finish.
    Closed,
}

impl PlanCase {
    /// Stores `value` as the plan of run `id`, first attempt.
    pub(crate) fn store_plan<Plan: Serialize + Sync>(
        &self,
        id: u64,
        value: &Plan,
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(async {
            let cache = self.stored_cache()?;
            cache.put_plan(&self.stored_key(id), value).await?;
            Ok::<(), Failure>(cache.finish_uploads().await?)
        })?;
        Ok(())
    }

    /// The plan run `id`'s first attempt stored; null when it stored none.
    pub(crate) fn read_stored_plan(&self, id: u64) -> Result<Value, Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let stored = runtime.block_on(async {
            let cache = self.stored_cache()?;
            Ok::<_, Failure>(cache.read_plan(&self.stored_key(id)).await?)
        })?;
        Ok(stored.unwrap_or(Value::Null))
    }

    /// The annotations stored `value` raises on a cache in `state`.
    pub(crate) fn store_plan_annotations<Plan: Serialize + Sync>(
        &self,
        state: StoreCacheState,
        value: &Plan,
    ) -> Result<String, Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let _entered = runtime.enter();
        let cache = self.stored_cache()?;
        if matches!(state, StoreCacheState::Closed) {
            runtime.block_on(cache.finish_uploads())?;
        }
        let seen = CaptureBuffer::default();
        let subscriber = LoggingSetup::with_level(LevelFilter::WARN)
            .build_subscriber(seen.clone());
        tracing::subscriber::with_default(subscriber, || {
            runtime.block_on(store_plan_in_cache(
                &cache,
                &self.stored_key(1),
                value,
            ));
        });
        Ok(StoppedBlocks::collect_outside_text(&seen.written_text()))
    }

    /// The key of run `id`'s first attempt.
    fn stored_key(&self, id: u64) -> RunKey {
        RunKey {
            repository: format!("{}/repo", self.owner_name()),
            run: RunId(id),
            attempt: RunAttempt(1),
        }
    }

    /// A cache on the case's team, staged in its directory; needs a runtime.
    fn stored_cache(&self) -> Result<RemoteCache, Failure> {
        let pairs = self
            .env_settings()
            .into_iter()
            .map(|(name, text)| (String::from(name), text));
        let staging = self.dir.path().join("stored");
        std::fs::create_dir_all(&staging)?;
        Ok(RemoteCache::connect_remote_cache(
            &pairs.into_iter().collect::<TurboSettings>(),
            staging,
        )?)
    }
}

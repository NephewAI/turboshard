//! Plans stored in the case's cache team for runs of its repository.

use serde::Serialize;

use super::Case;
use super::Failure;
use crate::commands::plan::archive::PlanArchive;
use crate::environment::LogLevel;
use crate::logging::LoggingSetup;
use crate::tests::support::{CaptureBuffer, StoppedBlocks};
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::cache::RunKey;
use turboshard_turbo::{RemoteCache, TurboSettings};

/// Whether the cache has already shut down when the plan is stored.
#[derive(Debug, Clone, Copy, bolero_generator::TypeGenerator)]
pub(crate) enum Cache {
    /// Uploads are accepted.
    Live,
    /// The cache refuses every upload and its finish.
    Closed,
}

/// What a store did: its result, the annotations it raised, and plan.json.
pub(crate) struct Stored {
    /// Whether the store returned `Ok`.
    pub(crate) ok: bool,
    /// What GitHub would read from stdout.
    pub(crate) annotations: String,
    /// The workspace's plan.json.
    pub(crate) local: Option<String>,
}

impl Case {
    /// Stores `value` as the plan of run `id`, first attempt.
    pub(crate) fn store_plan<Value: Serialize + Sync>(
        &self,
        id: u64,
        value: &Value,
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(async {
            let cache = self.stored_cache()?;
            cache.put_plan(&self.stored_key(id), value).await?;
            Ok::<(), Failure>(cache.finish_uploads().await?)
        })?;
        Ok(())
    }

    /// Stores `value` through the plan's archive on a cache in `state`.
    pub(crate) fn archive_plan<Value: Serialize + Sync>(
        &self,
        state: Cache,
        value: &Value,
    ) -> Result<Stored, Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let _entered = runtime.enter();
        let cache = self.stored_cache()?;
        if matches!(state, Cache::Closed) {
            runtime.block_on(cache.finish_uploads())?;
        }
        let archive = PlanArchive {
            workspace: self.root(),
            cache,
            key: self.stored_key(1),
        };
        let seen = CaptureBuffer::default();
        let subscriber = LoggingSetup::with_level(LogLevel::Warn)
            .build_subscriber(seen.clone());
        let result = tracing::subscriber::with_default(subscriber, || {
            runtime.block_on(archive.write_plan_locally_and_cache(value))
        });
        let local = self.root().join(".turboshard/plan.json");
        Ok(Stored {
            ok: result.is_ok(),
            annotations: StoppedBlocks::collect_outside_text(
                &seen.written_text(),
            ),
            local: std::fs::read_to_string(local).ok(),
        })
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

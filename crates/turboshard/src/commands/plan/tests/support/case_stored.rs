//! Plans stored in the case's cache team for runs of its repository.

use std::io::Write;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use super::Case;
use super::Failure;
use crate::commands::plan::archive::Archive;
use crate::environment::{
    Host, LogLevel, Repository, RunAttempt, RunId, VarName, VarValue,
};
use crate::logging::Logging;
use crate::turbo::cache::{RunKey, Staging};
use crate::turbo::{RemoteCache, TurboSettings};

/// Whether the cache has already shut down when the plan is stored.
#[derive(Debug, Clone, Copy, bolero_generator::TypeGenerator)]
pub(in crate::commands::plan::tests) enum Cache {
    /// Uploads are accepted.
    Live,
    /// The cache refuses every upload and its finish.
    Closed,
}

/// What a store did: its result, the annotations it raised, and plan.json.
pub(in crate::commands::plan::tests) struct Stored {
    /// Whether the store returned `Ok`.
    pub(in crate::commands::plan::tests) ok: bool,
    /// What GitHub would read from stdout.
    pub(in crate::commands::plan::tests) annotations: String,
    /// The workspace's plan.json.
    pub(in crate::commands::plan::tests) local: Option<String>,
}

/// A writer into a buffer shared with the test.
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut buffer) = self.0.lock() {
            buffer.extend_from_slice(bytes);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Case {
    /// Stores `value` as the plan of run `id`, first attempt.
    pub(in crate::commands::plan::tests) fn store_plan<
        Value: Serialize + Sync,
    >(
        &self,
        id: u64,
        value: &Value,
    ) -> Result<(), Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(async {
            let cache = self.stored_cache()?;
            cache.put_plan(&self.stored_key(id), value).await;
            Ok::<(), Failure>(cache.finish().await?)
        })?;
        Ok(())
    }

    /// Stores `value` through the plan's archive on a cache in `state`.
    pub(in crate::commands::plan::tests) fn archive_plan<
        Value: Serialize + Sync,
    >(
        &self,
        state: Cache,
        value: &Value,
    ) -> Result<Stored, Failure> {
        let runtime = tokio::runtime::Runtime::new()?;
        let _entered = runtime.enter();
        let cache = self.stored_cache()?;
        if matches!(state, Cache::Closed) {
            runtime.block_on(cache.finish())?;
        }
        let archive = Archive {
            workspace: self.root(),
            cache,
            key: Some(self.stored_key(1)),
        };
        let seen = Arc::new(Mutex::new(Vec::new()));
        let subscriber = Logging::with(LogLevel::Warn, Host::Github)
            .subscriber(std::io::sink, Shared(seen.clone()));
        let result = tracing::subscriber::with_default(subscriber, || {
            runtime.block_on(archive.store(value))
        });
        let bytes =
            seen.lock().map(|buffer| buffer.clone()).unwrap_or_default();
        let local = self.root().join(".turboshard/plan.json");
        Ok(Stored {
            ok: result.is_ok(),
            annotations: String::from_utf8_lossy(&bytes).into_owned(),
            local: std::fs::read_to_string(local).ok(),
        })
    }

    /// The key of run `id`'s first attempt.
    fn stored_key(&self, id: u64) -> RunKey {
        RunKey {
            repository: Repository::from(format!("{}/repo", self.owner())),
            run: RunId(id),
            attempt: RunAttempt(1),
        }
    }

    /// A cache on the case's team, staged in its directory; needs a runtime.
    fn stored_cache(&self) -> Result<RemoteCache, Failure> {
        let pairs = self
            .settings()
            .into_iter()
            .map(|(name, text)| (VarName::from(name), VarValue::from(text)));
        let staging = Staging(self.dir.path().join("stored"));
        std::fs::create_dir_all(&staging.0)?;
        Ok(RemoteCache::connect(
            &TurboSettings::from_pairs(pairs),
            staging,
        )?)
    }
}

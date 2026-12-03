//! A cache that has finished, then is asked to store and finish again.

use bolero_generator::TypeGenerator;

use crate::cache::{CacheError, RemoteCache, RunKey};
use crate::tests::support::{TestFailure, WrittenWorkspace};
use turboshard_plan::{RunAttempt, RunId};

/// A cache that has finished, then is asked to store and finish again.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FinishedCache {
    /// The plan stored late.
    plan: u8,
}

impl FinishedCache {
    /// A finished cache refuses new values and a second finish.
    pub(super) async fn check_after_finish(&self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let key = RunKey {
            repository: format!("o/late-{}", written.case),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let staging = written.root_dir();
        let cache = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        cache.finish_uploads().await?;
        assert!(cache.put_plan(&key, &self.plan).await.is_err());
        assert!(matches!(
            cache.finish_uploads().await,
            Err(CacheError::Cache(_))
        ));
        Ok(())
    }
}

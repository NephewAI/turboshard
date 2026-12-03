//! A plan of numbers read back as text.

use bolero_generator::TypeGenerator;

use crate::cache::{CacheError, RemoteCache, RunKey};
use crate::tests::support::{TestFailure, WrittenWorkspace};
use turboshard_plan::{RunAttempt, RunId};

/// How a stored plan is read back wrongly.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct MisreadPlan {
    /// The plan stored.
    plan: Vec<u16>,
}

impl MisreadPlan {
    /// A plan of numbers read as text fails to parse.
    pub(super) async fn check_misread_plan(&self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let key = RunKey {
            repository: format!("o/misread-{}", written.case),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let staging = written.root_dir();
        let cache = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        cache.put_plan(&key, &self.plan).await?;
        cache.finish_uploads().await?;
        let other = WrittenWorkspace::create_empty()?;
        let staging = other.root_dir();
        let reader = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        let read = reader.read_plan::<String>(&key).await;
        assert!(matches!(read, Err(CacheError::Value(_))), "{read:?}");
        Ok(())
    }
}

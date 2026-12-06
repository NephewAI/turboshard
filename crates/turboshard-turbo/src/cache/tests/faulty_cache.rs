//! A store that fails: the cache reports, never panics.

use bolero_generator::TypeGenerator;
use turboshard_plan::{RunAttempt, RunId, ShardName};

use crate::cache::{RemoteCache, RunKey};
use crate::tests::support::{TestFailure, WrittenWorkspace};

/// A shard to store under a cache whose staging directory is a file.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FaultyCache {
    /// The shard.
    shard: ShardName,
}

impl FaultyCache {
    /// Every store fails and nothing is stored.
    pub(super) async fn check_faulty_cache(&self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let key = RunKey {
            repository: format!("o/fault-{}", written.case),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let dir = tempfile::tempdir()?;
        let path = dir.path().to_path_buf();
        let settings = written.turbo_settings();
        let cache = RemoteCache::connect_remote_cache(&settings, path.clone())?;
        drop(dir);
        tokio::fs::write(&path, "").await?;
        assert!(cache.put_plan(&key, &1u8).await.is_err());
        assert!(cache.put_failed(&key, &self.shard, &[]).await.is_err());
        Ok(())
    }
}

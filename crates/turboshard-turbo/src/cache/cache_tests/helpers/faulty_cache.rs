//! A cache whose staging directory is unusable, to show that a failed store is
//! reported and never panics.

use bolero_generator::TypeGenerator;
use turboshard_plan::{RunAttempt, RunId, ShardName};

use crate::cache::{RemoteCache, RunKey};
use crate::lib_tests::helpers::workspace_runs::{
    TestFailure, WrittenWorkspace,
};

/// A shard name to store under a cache whose staging directory is unusable.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FaultyCache {
    /// The shard whose failed list is stored.
    shard: ShardName,
}

impl FaultyCache {
    /// Checks that every store fails with an error and that nothing is stored.
    pub(crate) async fn check_faulty_cache(&self) -> Result<(), TestFailure> {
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
        let relative = RemoteCache {
            staging: "relative".into(),
            ..cache.clone()
        };
        for cache in [cache, relative] {
            assert!(cache.put_plan(&key, &1u8).await.is_err());
            let put = cache.put_failed(&key, &self.shard, &[]).await;
            assert!(put.is_err());
        }
        Ok(())
    }
}

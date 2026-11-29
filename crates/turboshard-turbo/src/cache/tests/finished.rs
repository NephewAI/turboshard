//! A cache that has finished, then is asked to store and finish again.

use bolero_generator::TypeGenerator;

use crate::cache::{CacheError, RemoteCache, RunKey};
use crate::tests::support::{Failure, Written};
use turboshard_plan::{RunAttempt, RunId};

/// A cache that has finished, then is asked to store and finish again.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Finished {
    /// The plan stored late.
    plan: u8,
}

impl Finished {
    /// A finished cache refuses new values and a second finish.
    pub(super) async fn check(&self) -> Result<(), Failure> {
        let written = Written::mock_only()?;
        let key = RunKey {
            repository: format!("o/late-{}", written.case),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let staging = written.root();
        let cache = RemoteCache::connect(&written.settings(), staging)?;
        cache.finish().await?;
        assert!(cache.put_plan(&key, &self.plan).await.is_err());
        assert!(matches!(cache.finish().await, Err(CacheError::Cache(_))));
        Ok(())
    }
}

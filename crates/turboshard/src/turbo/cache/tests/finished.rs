//! A cache that has finished, then is asked to store and finish again.

use bolero_generator::TypeGenerator;

use crate::environment::{Repository, RunAttempt, RunId};
use crate::turbo::cache::{CacheError, RemoteCache, RunKey, Staging, Stored};
use crate::turbo::tests::support::{Failure, Written};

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
            repository: Repository::from(format!("o/late-{}", written.case)),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let staging = Staging(written.root());
        let cache = RemoteCache::connect(&written.settings(), staging)?;
        cache.finish().await?;
        assert_eq!(cache.put_plan(&key, &self.plan).await, Stored::Warned);
        assert!(matches!(cache.finish().await, Err(CacheError::Cache(_))));
        Ok(())
    }
}

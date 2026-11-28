//! A plan of numbers read back as text.

use bolero_generator::TypeGenerator;

use crate::environment::{Repository, RunAttempt, RunId};
use crate::turbo::cache::{CacheError, RemoteCache, RunKey, Staging, Stored};
use crate::turbo::tests::support::{Failure, Written};

/// How a stored plan is read back wrongly.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Misread {
    /// The plan stored.
    plan: Vec<u16>,
}

impl Misread {
    /// A plan of numbers read as text fails to parse.
    pub(super) async fn check(&self) -> Result<(), Failure> {
        let written = Written::mock_only()?;
        let key = RunKey {
            repository: Repository::from(format!("o/misread-{}", written.case)),
            run: RunId(1),
            attempt: RunAttempt(1),
        };
        let staging = Staging(written.root());
        let cache = RemoteCache::connect(&written.settings(), staging)?;
        assert_eq!(cache.put_plan(&key, &self.plan).await, Stored::Queued);
        cache.finish().await?;
        let other = Written::mock_only()?;
        let staging = Staging(other.root());
        let reader = RemoteCache::connect(&written.settings(), staging)?;
        let read = reader.plan::<String>(&key).await;
        assert!(matches!(read, Err(CacheError::Value(_))), "{read:?}");
        Ok(())
    }
}

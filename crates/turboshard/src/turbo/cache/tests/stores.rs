//! A plan and a failed list stored through one cache, read through another.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use crate::environment::{Repository, RunAttempt};
use crate::turbo::cache::{FailedList, RemoteCache, RunKey, Staging, Stored};
use crate::turbo::tests::support::{Failure, Git, Written};

/// A plan and a failed list to store under a run key and shard.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Stores {
    /// The run attempt.
    key: RunKey,
    /// The shard.
    shard: ShardName,
    /// The failed list.
    failed: FailedList,
    /// The plan, as any serde value.
    plan: Vec<u16>,
}

impl Stores {
    /// The run key made unique to a case, so cases share no artifacts.
    fn keyed(&self, case: usize) -> RunKey {
        let repository = format!("{}/{case}", self.key.repository);
        RunKey {
            repository: Repository::from(repository),
            ..self.key.clone()
        }
    }

    /// Stores the plan and failed list, and waits for the uploads.
    async fn store(
        &self,
        key: &RunKey,
        written: &Written,
    ) -> Result<(), Failure> {
        let staging = Staging(written.root());
        let first = RemoteCache::connect(&written.settings(), staging)?;
        assert_eq!(first.put_plan(key, &self.plan).await, Stored::Queued);
        let put = first.put_failed(key, &self.shard, &self.failed).await;
        assert_eq!(put, Stored::Queued);
        Ok(first.finish().await?)
    }

    /// Stores through one cache and reads back through another.
    pub(super) async fn check(&self) -> Result<(), Failure> {
        let written = Written::mock_only()?;
        let key = self.keyed(written.case);
        self.store(&key, &written).await?;
        let other = Git::scratch()?;
        let staging = Staging(other.path().to_path_buf());
        let second = RemoteCache::connect(&written.settings(), staging)?;
        let plan = second.plan::<Vec<u16>>(&key).await?;
        assert_eq!(plan, Some(self.plan.clone()));
        let failed = second.failed(&key, &self.shard).await?;
        assert_eq!(failed, Some(self.failed.clone()));
        let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
        let missing = RunKey { attempt, ..key };
        assert_eq!(second.plan::<Vec<u16>>(&missing).await?, None);
        assert_eq!(second.failed(&missing, &self.shard).await?, None);
        Ok(second.finish().await?)
    }
}

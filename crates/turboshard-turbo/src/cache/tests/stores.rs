//! A plan and a failed list stored through one cache, read through another.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use crate::cache::{FailedList, RemoteCache, RunKey};
use crate::tests::support::{GitFixture, TestFailure, WrittenWorkspace};
use turboshard_plan::RunAttempt;

/// A plan and a failed list to store under a run key and shard.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct StoreRoundTrip {
    /// The run attempt.
    key: RunKey,
    /// The shard.
    shard: ShardName,
    /// The failed list.
    failed: FailedList,
    /// The plan, as any serde value.
    plan: Vec<u16>,
}

impl StoreRoundTrip {
    /// The run key made unique to a case, so cases share no artifacts.
    fn key_for_case(&self, case: usize) -> RunKey {
        let repository = format!("{}/{case}", self.key.repository);
        RunKey {
            repository,
            ..self.key.clone()
        }
    }

    /// Stores the plan and failed list, and waits for the uploads.
    async fn store_plan_and_failed(
        &self,
        key: &RunKey,
        written: &WrittenWorkspace,
    ) -> Result<(), TestFailure> {
        let staging = written.root_dir();
        let staged = staging.join(".turbo/turboshard");
        let first = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        first.put_plan(key, &self.plan).await?;
        assert!(staged.join(key.plan_hash()).is_dir());
        first.put_failed(key, &self.shard, &self.failed).await?;
        assert!(staged.join(key.failed_hash(&self.shard)).is_dir());
        Ok(first.finish_uploads().await?)
    }

    /// Stores through one cache and reads back through another.
    pub(super) async fn check_round_trip(&self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::mock_only()?;
        let key = self.key_for_case(written.case);
        self.store_plan_and_failed(&key, &written).await?;
        let other = GitFixture::make_scratch_dir()?;
        let staging = other.path().to_path_buf();
        let second = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        let plan = second.read_plan::<Vec<u16>>(&key).await?;
        assert_eq!(plan, Some(self.plan.clone()));
        let failed = second.read_failed(&key, &self.shard).await?;
        assert_eq!(failed, Some(self.failed.clone()));
        let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
        let missing = RunKey { attempt, ..key };
        assert_eq!(second.read_plan::<Vec<u16>>(&missing).await?, None);
        assert_eq!(second.read_failed(&missing, &self.shard).await?, None);
        Ok(second.finish_uploads().await?)
    }
}

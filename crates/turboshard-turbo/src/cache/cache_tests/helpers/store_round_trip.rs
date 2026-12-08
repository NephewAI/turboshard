//! A plan and a failed list stored through one cache and read back through
//! another.

use bolero_generator::{TypeGenerator, produce};
use turboshard_plan::ShardName;

use crate::TurboError;
use crate::cache::{FailedRecord, RemoteCache, RunKey};
use crate::lib_tests::helpers::workspace_runs::{
    TestFailure, WrittenWorkspace,
};
use turboshard_plan::RunAttempt;

/// A plan and a failed list to store under a run key and a shard.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct StoreRoundTrip {
    /// The run attempt that the values are stored under.
    key: RunKey,
    /// The shard that the failed list is stored under.
    shard: ShardName,
    /// The failed task list to store.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    failed: Vec<FailedRecord>,
    /// The plan to store, which can be any serde value.
    plan: Vec<u16>,
}

impl StoreRoundTrip {
    /// Returns the run key made unique to a case, so that cases share no
    /// artifacts.
    fn key_for_case(&self, case: usize) -> RunKey {
        let repository = format!("{}/{case}", self.key.repository);
        RunKey {
            repository,
            ..self.key.clone()
        }
    }

    /// Stores the plan and failed list, finishes the uploads, and checks that a
    /// later store is refused.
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
        assert!(staged.join(key.derive_plan_hash()).is_dir());
        first.put_failed(key, &self.shard, &self.failed).await?;
        assert!(staged.join(key.derive_failed_hash(&self.shard)).is_dir());
        first.finish_uploads().await?;
        let late = first.put_plan(key, &self.plan).await;
        let again = first.finish_uploads().await;
        let refused =
            matches!((&late, &again), (Err(_), Err(TurboError::Cache(_))));
        assert!(refused, "{late:?} {again:?}");
        Ok(())
    }

    /// Stores through one cache and reads back through another, and checks that
    /// the values match.
    pub(crate) async fn check_round_trip(&self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let key = self.key_for_case(written.case);
        self.store_plan_and_failed(&key, &written).await?;
        let other = tempfile::tempdir()?;
        let staging = other.path().to_path_buf();
        let second = RemoteCache::connect_remote_cache(
            &written.turbo_settings(),
            staging,
        )?;
        let plan = second.read_plan::<Vec<u16>>(&key).await?;
        let wrong = second.read_plan::<String>(&key).await;
        let failed = second.read_failed(&key, &self.shard).await?;
        let attempt = RunAttempt(key.attempt.0.wrapping_add(1));
        let missing = RunKey { attempt, ..key };
        let absent = (
            second.read_plan::<Vec<u16>>(&missing).await?,
            second.read_failed(&missing, &self.shard).await?,
        );
        let stored = (Some(self.plan.clone()), Some(self.failed.clone()));
        assert_eq!(((plan, failed), absent), (stored, (None, None)));
        assert!(matches!(wrong, Err(TurboError::Json(_))), "{wrong:?}");
        Ok(second.finish_uploads().await?)
    }
}

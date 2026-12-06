//! Where failed tasks go: the remote cache.

use turboshard_turbo::shard::ShardOutcome;

use super::RunError;
use super::shard_run::ShardRun;

impl ShardRun<'_> {
    /// Stores a non-empty failed list in the remote cache, where the gate reads it.
    pub(super) async fn store_failed(
        &self,
        outcome: &ShardOutcome,
    ) -> Result<(), RunError> {
        let entry = self.shard_entry();
        let list = outcome.failed_records(entry);
        if list.0.is_empty() {
            return Ok(());
        }
        let key = self.environment.run_key()?;
        let staging = self.workspace.temp.clone();
        let cache = self.environment.connect_cache(staging)?;
        let stored = cache.put_failed(&key, &entry.name, &list).await;
        stored
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't store the failed list");
            })
            .ok();
        Ok(cache.finish_uploads().await?)
    }
}

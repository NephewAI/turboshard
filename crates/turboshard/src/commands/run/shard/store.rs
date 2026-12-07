//! The method that stores a shard's failed tasks in the remote cache.

use turboshard_turbo::ShardOutcome;

use super::run::ShardRun;

impl ShardRun<'_> {
    /// Stores the failed list in the cache for the gate to read; an empty list
    /// is not stored.
    pub(super) async fn store_failed(
        &self,
        outcome: &ShardOutcome,
    ) -> eyre::Result<()> {
        let entry = self.shard_entry();
        let list = outcome.failed_records();
        if list.is_empty() {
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

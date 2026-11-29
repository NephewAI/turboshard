//! Where failed tasks go: the remote cache.

use turboshard_plan::MatrixEntry;

use super::RunError;
use crate::commands::CheckoutWorkspace;
use crate::commands::RunKeys;
use crate::environment::ProcessEnvironment;
use turboshard_turbo::cache::FailedList;

/// Stores a shard's failed list.
#[derive(Debug, Clone, Copy)]
pub struct FailedStore<'a> {
    /// The run's environment.
    pub environment: &'a ProcessEnvironment,
    /// Where the shard ran.
    pub workspace: &'a CheckoutWorkspace,
    /// The shard.
    pub entry: &'a MatrixEntry,
}

impl FailedStore<'_> {
    /// Stores a non-empty list under this run, attempt and shard.
    pub async fn save_failed_list(
        &self,
        list: &FailedList,
    ) -> Result<(), RunError> {
        if list.0.is_empty() {
            return Ok(());
        }
        let key = RunKeys::of_context(&self.environment.run)?;
        let staging = self.workspace.temp.clone();
        let cache = self.environment.connect_cache(staging)?;
        let stored = cache.put_failed(&key, &self.entry.name, list).await;
        stored
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't store the failed list");
            })
            .ok();
        Ok(cache.finish_uploads().await?)
    }
}

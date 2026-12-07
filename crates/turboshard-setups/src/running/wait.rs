//! This module waits for the setups that a task or shard needs.

use std::collections::BTreeSet;

use futures::future::try_join_all;
use turboshard_plan::CapName;

use super::RunningSetups;
use crate::error::FailedSetupError;
use crate::running::exports::SetupExports;

impl RunningSetups {
    /// # Wait For Setups
    ///
    /// Waits for every needed setup and merges their exports. A capability with
    /// no setup counts as ready.
    pub async fn wait_for(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> Result<SetupExports, FailedSetupError> {
        let inner = &self.inner;
        let picked: Vec<_> = (inner.order.iter())
            .filter(|cap| needs.contains(*cap))
            .filter_map(|cap| inner.ready.get(cap).cloned())
            .collect();
        let all = try_join_all(
            picked
                .into_iter()
                .map(|ready| async move { ready.await.result }),
        )
        .await?;
        Ok(all
            .into_iter()
            .fold(SetupExports::default(), |mut all, one| {
                all.overlay_later(&one);
                all
            }))
    }
}

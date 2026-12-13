//! This module waits for the setups that a task or shard needs.

use std::collections::{BTreeMap, BTreeSet};

use futures::future::try_join_all;
use turboshard_plan::CapName;

use super::RunningSetups;
use crate::error::FailedSetupError;
use crate::protocol::EntryName;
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
        let all = self.wait_for_each(needs).await?;
        Ok(all
            .into_iter()
            .fold(SetupExports::default(), |mut all, one| {
                all.overlay_later(&one);
                all
            }))
    }

    /// # Wait For Setup Outputs
    ///
    /// Waits for every needed setup and merges the outputs of their top-level
    /// steps: the setups in merge order, a later one winning. A capability
    /// with no setup counts as ready and has none.
    pub async fn wait_for_outputs(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> Result<BTreeMap<EntryName, String>, FailedSetupError> {
        let all = self.wait_for_each(needs).await?;
        Ok(all.into_iter().flat_map(|one| one.outputs).collect())
    }

    /// Waits for every needed setup and gives each one's result in merge order.
    async fn wait_for_each(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> Result<Vec<SetupExports>, FailedSetupError> {
        let inner = &self.inner;
        let picked: Vec<_> = (inner.order.iter())
            .filter(|cap| needs.contains(*cap))
            .filter_map(|cap| inner.ready.get(cap).cloned())
            .collect();
        try_join_all(
            picked
                .into_iter()
                .map(|ready| async move { ready.await.result }),
        )
        .await
    }
}

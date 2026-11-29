//! Waiting for the setups a task or shard needs.

use std::collections::BTreeSet;

use futures::future::try_join_all;
use turboshard_plan::CapName;

use super::Setups;
use crate::exports::{Exports, SetupFailed};

impl Setups {
    /// Waits for every needed setup; one with no setup is ready.
    pub async fn wait_for(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> Result<Exports, SetupFailed> {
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
        Ok(all.into_iter().fold(Exports::default(), |mut all, one| {
            all.env.extend(one.env);
            all.path.extend(one.path);
            all
        }))
    }
}

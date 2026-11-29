//! Waiting for the setups a task or shard needs.

use std::collections::BTreeSet;

use futures::future::try_join_all;
use turboshard_plan::CapName;

use super::Setups;
use crate::readiness::{Exports, Readiness, Waiting};

impl Readiness for Setups {
    /// Waits for every needed setup; one with no setup is ready.
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        let inner = &self.inner;
        let picked: Vec<_> = (inner.order.iter())
            .filter(|cap| needs.contains(*cap))
            .filter_map(|cap| inner.ready.get(cap).cloned())
            .collect();
        Box::pin(async move {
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
        })
    }
}

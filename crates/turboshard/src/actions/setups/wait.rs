//! Waiting for the setups a task or shard needs.

use std::collections::BTreeSet;

use futures::future::try_join_all;
use turboshard_plan::CapName;

use super::Setups;
use crate::readiness::{Exports, Readiness, Waiting};

impl Readiness for Setups {
    /// Waits for every needed setup; one with no setup is ready.
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        let picked: Vec<_> = self
            .inner
            .order
            .iter()
            .filter(|cap| needs.contains(*cap))
            .filter_map(|cap| {
                self.inner
                    .ready
                    .get(cap)
                    .map(|ready| (cap.clone(), ready.clone()))
            })
            .collect();
        Box::pin(async move {
            let all = try_join_all(
                picked.into_iter().map(|(cap, ready)| ready.settle(cap)),
            )
            .await?;
            let mut merged = Exports::default();
            for exports in all {
                merged.env.extend(exports.env);
                merged.path.extend(exports.path);
            }
            Ok(merged)
        })
    }
}

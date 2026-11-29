//! Lets turbo's scheduler wait on a shard's setups.

use std::collections::BTreeSet;

use turboshard_plan::CapName;
use turboshard_setups::RunningSetups;
use turboshard_turbo::readiness::{Exports, Readiness, SetupFailed, Waiting};

/// A shard's setups, as the capabilities turbo's tasks wait for.
#[derive(Debug, Clone)]
pub(super) struct SetupGate(pub(super) RunningSetups);

impl Readiness for SetupGate {
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        let setups = self.0.clone();
        let needs = needs.clone();
        Box::pin(async move {
            let waited = setups.wait_for(&needs).await;
            waited
                .map(|ready| Exports {
                    env: ready.env,
                    path: ready.path,
                })
                .map_err(|failed| SetupFailed {
                    capability: failed.capability,
                    reason: failed.reason,
                })
        })
    }
}

//! The adapter that lets turbo's scheduler wait for a shard's running setups.

use std::collections::BTreeSet;

use turboshard_plan::{CapName, TaskEnd, TaskKey};
use turboshard_setups::RunningSetups;
use turboshard_turbo::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, SetupExports,
};

/// The running setups of a shard, which turbo's tasks wait on as capabilities
/// before they start.
#[derive(Debug, Clone)]
pub(super) struct SetupGate(pub(super) RunningSetups);

impl CapabilityReadiness for SetupGate {
    fn wait_for_capabilities(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        let setups = self.0.clone();
        let needs = needs.clone();
        Box::pin(async move {
            let waited = setups.wait_for(&needs).await;
            waited
                .map(|ready| SetupExports {
                    env: ready.env,
                    path: ready.path,
                })
                .map_err(|failed| CapabilitySetupError {
                    capability: failed.capability,
                    reason: failed.reason,
                })
        })
    }

    fn note_task_end(&self, task: &TaskKey, end: TaskEnd) {
        self.0.note_task_end(task, end);
    }
}

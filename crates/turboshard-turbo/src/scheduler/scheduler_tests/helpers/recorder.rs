//! A capability readiness that records what each gate asked for.

use std::collections::BTreeSet;
use std::sync::Mutex;

use turboshard_plan::{CapName, EnvVar};

use crate::scheduler::{CapabilityReadiness, ExportsFuture, SetupExports};

/// Records what each gate asked for, and exports one variable and one
/// directory.
#[derive(Default)]
pub(crate) struct ScheduleRecorder {
    /// The capabilities of each wait, in the order the waits happened.
    asked: Mutex<Vec<BTreeSet<CapName>>>,
}

impl CapabilityReadiness for ScheduleRecorder {
    fn wait_for_capabilities(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(needs.clone());
        let mut exports = SetupExports::default();
        exports.path.push("/exported".into());
        exports
            .env
            .insert(EnvVar::from("A"), String::from("export"));
        Box::pin(async move { Ok(exports) })
    }
}

//! A capability readiness that records the needs of every wait.

use std::collections::BTreeSet;
use std::sync::Mutex;

use turboshard_plan::CapName;

use crate::scheduler::{CapabilityReadiness, ExportsFuture, SetupExports};

/// A readiness that records every wait.
#[derive(Default)]
pub(crate) struct RecordingSetups {
    /// The needs of each wait, as a set of distinct capability sets.
    asked: Mutex<BTreeSet<BTreeSet<CapName>>>,
}

impl RecordingSetups {
    /// Collects the distinct needs asked so far.
    pub(crate) fn collect_asked_needs(&self) -> BTreeSet<BTreeSet<CapName>> {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl CapabilityReadiness for RecordingSetups {
    fn wait_for_capabilities(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(needs.clone());
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

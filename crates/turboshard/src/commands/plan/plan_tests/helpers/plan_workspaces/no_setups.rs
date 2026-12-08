//! Test code for a shard whose setups are all ready at once.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use turboshard_turbo::{CapabilityReadiness, ExportsFuture, SetupExports};

/// Every capability is ready at once.
pub(crate) struct NoSetups;

impl CapabilityReadiness for NoSetups {
    fn wait_for_capabilities(&self, _: &BTreeSet<CapName>) -> ExportsFuture {
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

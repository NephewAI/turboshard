//! A shard with no setups.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use turboshard_turbo::readiness::{
    CapabilityReadiness, ExportsFuture, SetupExports,
};

/// Every capability is ready at once.
pub(super) struct NoSetups;

impl CapabilityReadiness for NoSetups {
    fn wait_for_capabilities(&self, _: &BTreeSet<CapName>) -> ExportsFuture {
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use crate::scheduler::{CapabilityReadiness, ExportsFuture, SetupExports};

/// A shard with no setups: every capability is ready at once.
pub(crate) struct NoSetups;

impl CapabilityReadiness for NoSetups {
    fn wait_for_capabilities(
        &self,
        _needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

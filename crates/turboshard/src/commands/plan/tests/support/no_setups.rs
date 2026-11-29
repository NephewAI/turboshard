//! A shard with no setups.

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use turboshard_turbo::readiness::{Exports, Readiness, Waiting};

/// Every capability is ready at once.
pub(super) struct NoSetups;

impl Readiness for NoSetups {
    fn wait(&self, _: &BTreeSet<CapName>) -> Waiting {
        Box::pin(async { Ok(Exports::default()) })
    }
}

use std::collections::BTreeSet;

use turboshard_plan::CapName;

use crate::readiness::{Exports, Readiness, Waiting};

/// A shard with no setups: every capability is ready at once.
pub(crate) struct NoSetups;

impl Readiness for NoSetups {
    fn wait(&self, _needs: &BTreeSet<CapName>) -> Waiting {
        Box::pin(async { Ok(Exports::default()) })
    }
}

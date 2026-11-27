//! The part of `plan.json` the gate reads.

use serde::{Deserialize, Serialize};

use super::PlannedShard;

/// The part of `plan.json` the gate reads: the shards.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlan {
    /// Every shard the plan made.
    #[serde(default)]
    pub shards: Vec<PlannedShard>,
}

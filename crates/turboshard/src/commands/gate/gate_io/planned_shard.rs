//! A shard of the plan, as the gate needs it.

use serde::{Deserialize, Serialize};
use turboshard_plan::{PoolName, RenderedRunsOn, ShardName};

/// A shard of the plan, as the gate needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedShard {
    /// Its name.
    pub name: ShardName,
    /// Its pool.
    pub pool: PoolName,
    /// The runner it asked for.
    #[serde(rename = "runs-on")]
    pub runs_on: RenderedRunsOn,
}

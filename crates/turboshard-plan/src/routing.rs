//! Routing classes: units that share one list of eligible pools.

use serde::Serialize;

use crate::names::JobGroup;
use crate::time::DurationMillis;

/// A unit's position in the plan.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize,
)]
#[serde(transparent)]
pub struct UnitIndex(pub usize);

/// Units that share one list of eligible pools, in one job group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoutingClass {
    /// The job group of the pools.
    pub(crate) group: JobGroup,
    /// The units' positions, which fill only this class's shards.
    pub(crate) units: Vec<usize>,
    /// The eligible pools' positions, best first.
    pub(crate) pools: Vec<usize>,
    /// Their planned time.
    pub(crate) duration: DurationMillis,
}

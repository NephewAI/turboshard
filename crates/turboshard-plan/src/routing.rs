//! Routing classes: units that share one list of eligible pools.

use bolero_generator::{TypeGenerator, produce};
use serde::Serialize;

use crate::names::JobGroup;
use crate::time::DurationMillis;

/// A unit's position in the plan.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct UnitIndex(#[generator(0..400usize)] pub usize);

/// A pool's position in the profile.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct PoolIndex(#[generator(0..4usize)] pub usize);

/// Units that share one list of eligible pools, in one job group.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct RoutingClass {
    /// The job group of the pools.
    pub group: JobGroup,
    /// The units, which fill only this class's shards.
    #[generator(produce::<Vec<_>>().with().len(1usize..=300))]
    pub units: Vec<UnitIndex>,
    /// Their planned time.
    pub duration: DurationMillis,
    /// The best pool: highest priority, then cheapest.
    pub first_choice: PoolIndex,
    /// The other eligible pools, best first.
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub then: Vec<PoolIndex>,
}

impl RoutingClass {
    /// The eligible pools, best first.
    pub fn best_pools(&self) -> impl Iterator<Item = PoolIndex> + '_ {
        std::iter::once(self.first_choice).chain(self.then.iter().copied())
    }
}

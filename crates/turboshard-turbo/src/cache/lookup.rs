//! What the cache holds for one hash.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator};
use turboshard_plan::CacheState;

/// What the cache holds for one hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CacheLookup {
    /// Cached, with the task's recorded duration.
    Hit(#[generator((0..600_000u64).map_gen(Duration::from_millis))] Duration),
    /// Not cached, or the lookup failed, which turbo answers the same way.
    Miss,
}

impl From<&CacheLookup> for CacheState {
    fn from(lookup: &CacheLookup) -> Self {
        match lookup {
            CacheLookup::Hit(_) => Self::Hit,
            CacheLookup::Miss => Self::Miss,
        }
    }
}

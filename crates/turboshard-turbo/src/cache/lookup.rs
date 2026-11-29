//! What the cache holds for one hash.

use bolero_generator::TypeGenerator;
use turboshard_plan::{CacheState, DurationMillis};

/// What the cache holds for one hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CacheLookup {
    /// Cached, with the task's recorded duration.
    Hit(DurationMillis),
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

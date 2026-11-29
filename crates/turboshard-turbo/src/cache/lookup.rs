//! What the cache holds for one hash.

use bolero_generator::TypeGenerator;
use turboshard_plan::{CacheState, DurationMillis};

/// What the cache holds for one hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Lookup {
    /// Cached, with the task's recorded duration.
    Hit(DurationMillis),
    /// Not cached, or the lookup failed, which turbo answers the same way.
    Miss,
}

impl From<&Lookup> for CacheState {
    fn from(lookup: &Lookup) -> Self {
        match lookup {
            Lookup::Hit(_) => Self::Hit,
            Lookup::Miss => Self::Miss,
        }
    }
}

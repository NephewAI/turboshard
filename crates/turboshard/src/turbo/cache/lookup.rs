//! What the cache holds for one hash.

use bolero_generator::TypeGenerator;
use turboshard_plan::DurationMillis;

/// What the cache holds for one hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Lookup {
    /// Cached, with the task's recorded duration.
    Hit(DurationMillis),
    /// Not cached, or the lookup failed, which turbo answers the same way.
    Miss,
}

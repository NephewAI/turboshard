//! The answer a cache lookup gives for one task hash.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator};
use turboshard_plan::CacheState;

/// # Cache Lookup Result
///
/// What the remote cache holds for one task hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum CacheLookup {
    /// The task is cached, with the duration that turbo recorded for it.
    Hit(#[generator((0..600_000u64).map_gen(Duration::from_millis))] Duration),
    /// The task is not cached, or the lookup failed, which turbo reports in the
    /// same way.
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

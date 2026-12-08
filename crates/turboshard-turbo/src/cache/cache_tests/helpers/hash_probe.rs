//! One hash that a lookup asks the cache for, and the types that describe what
//! the cache holds.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use turboshard_plan::TaskHash;

/// One hash that the cache is asked for, and whether the cache holds it.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct HashProbe {
    /// The hash as a number, written as 16 hex characters.
    #[generator(0..400u32)]
    pub(crate) hash: u32,
    /// Whether the cache holds the hash.
    pub(crate) hit: bool,
    /// The duration in milliseconds that the cache records for the hash.
    #[generator(1..5_000u32)]
    pub(crate) millis: u32,
}

/// What the cache holds for each distinct hash, where the first probe for a
/// hash wins.
pub(crate) type HeldHashes = BTreeMap<TaskHash, Option<u32>>;

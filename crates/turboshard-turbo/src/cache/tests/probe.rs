//! One hash the cache is asked for.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use turboshard_plan::TaskHash;

/// One hash the cache is asked for, and whether it holds it.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct HashProbe {
    /// The hash as a number, written as 16 hex characters.
    #[generator(0..400u32)]
    pub(super) hash: u32,
    /// Whether the cache holds it.
    pub(super) hit: bool,
    /// The duration it records.
    #[generator(1..5_000u32)]
    pub(super) millis: u32,
}

/// What the cache holds for each distinct hash, the first probe winning.
pub(super) type HeldHashes = BTreeMap<TaskHash, Option<u32>>;

//! Whether the cache hit each hash a lookup asked about.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use turboshard_plan::TaskHash;

use super::CacheLookup;

/// Hit or miss for each hash a lookup asked about.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct HashAnswers(pub BTreeMap<TaskHash, CacheLookup>);

impl HashAnswers {
    /// Whether some hash was asked and none of them hit.
    #[must_use]
    pub fn has_only_misses(&self) -> bool {
        !self.0.is_empty()
            && self.0.values().all(|lookup| *lookup == CacheLookup::Miss)
    }
}

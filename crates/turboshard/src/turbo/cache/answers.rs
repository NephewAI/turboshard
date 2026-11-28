//! The answer for every hash asked.

use std::collections::BTreeMap;

use bolero_generator::TypeGenerator;
use turboshard_plan::{CacheState, DurationMillis, TaskHash};

use super::Lookup;

/// The answer for every hash asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, TypeGenerator)]
pub struct Answers(pub BTreeMap<TaskHash, Lookup>);

impl Answers {
    /// The planner's view of each hash.
    #[must_use]
    pub fn states(&self) -> BTreeMap<TaskHash, CacheState> {
        let state = |lookup: &Lookup| match lookup {
            Lookup::Hit(_) => CacheState::Hit,
            Lookup::Miss => CacheState::Miss,
        };
        self.0
            .iter()
            .map(|(hash, lookup)| (hash.clone(), state(lookup)))
            .collect()
    }

    /// The recorded duration of each hit.
    #[must_use]
    pub fn durations(&self) -> BTreeMap<TaskHash, DurationMillis> {
        let hit = |(hash, lookup): (&TaskHash, &Lookup)| match lookup {
            Lookup::Hit(duration) => Some((hash.clone(), *duration)),
            Lookup::Miss => None,
        };
        self.0.iter().filter_map(hit).collect()
    }
}

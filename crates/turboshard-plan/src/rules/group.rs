//! Reading relations as maps.

use std::collections::{BTreeMap, BTreeSet};

/// Groups pairs by their first element into sorted sets.
pub(crate) fn group_pairs<A: Ord, B: Ord>(
    pairs: impl Iterator<Item = (A, B)>,
) -> BTreeMap<A, BTreeSet<B>> {
    pairs.fold(BTreeMap::new(), |mut groups, (key, value)| {
        groups
            .entry(key)
            .or_insert_with(BTreeSet::new)
            .insert(value);
        groups
    })
}

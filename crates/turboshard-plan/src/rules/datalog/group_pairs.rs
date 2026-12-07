//! A helper that turns a relation of pairs into a map of sorted sets.

use std::collections::{BTreeMap, BTreeSet};

/// Groups pairs by their first element into sorted sets of second elements.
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

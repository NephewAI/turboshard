//! The keys whose values differ between two maps, plan against shard.

use std::collections::{BTreeMap, BTreeSet};

/// What the plan and the shard hold under one key.
pub(super) enum Held<'a, Value> {
    /// Both hold a value, and the values differ.
    Differs(&'a Value, &'a Value),
    /// Only the plan holds a value.
    PlanOnly(&'a Value),
    /// Only the shard holds a value.
    ShardOnly(&'a Value),
}

impl<'a, Value: PartialEq> Held<'a, Value> {
    /// Compares what the plan and the shard hold, and returns `None` when
    /// they hold equal values or nothing.
    fn compare(
        plan: Option<&'a Value>,
        shard: Option<&'a Value>,
    ) -> Option<Self> {
        match (plan, shard) {
            (Some(left), Some(right)) if left != right => {
                Some(Self::Differs(left, right))
            }
            (Some(left), None) => Some(Self::PlanOnly(left)),
            (None, Some(right)) => Some(Self::ShardOnly(right)),
            _ => None,
        }
    }
}

/// One key of the plan's and the shard's maps whose values differ.
pub(super) struct Difference<'a, Key, Value> {
    /// The key.
    pub(super) key: &'a Key,
    /// What each side holds under it.
    pub(super) held: Held<'a, Value>,
}

impl<'a, Key: Ord, Value: PartialEq> Difference<'a, Key, Value> {
    /// Lists each key of the two maps whose value differs or that only one
    /// holds, in key order.
    pub(super) fn list_differences(
        plan: &'a BTreeMap<Key, Value>,
        shard: &'a BTreeMap<Key, Value>,
    ) -> Vec<Self> {
        let keys: BTreeSet<&Key> = plan.keys().chain(shard.keys()).collect();
        keys.into_iter()
            .filter_map(|key| {
                let held = Held::compare(plan.get(key), shard.get(key))?;
                Some(Self { key, held })
            })
            .collect()
    }
}

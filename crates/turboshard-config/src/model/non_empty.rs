//! A collection the file must fill: its schema asks for an item.

use std::hash::Hash;
use std::ops::Deref;

use bolero_generator::{TypeGenerator, ValueGenerator};
use indexmap::IndexMap;
use serde::Serialize;
use turboshard_plan::PoolName;

mod fillable_collection;
mod index_map_fillable;
mod non_empty_serde;
mod vec_fillable;

pub use fillable_collection::FillableCollection;

/// The pools of a profile, at least one.
pub type PoolNames = NonEmpty<Vec<PoolName>>;

/// A collection with at least one entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(transparent)]
pub struct NonEmpty<C: FillableCollection>(
    #[generator(C::generate_filled())] C,
);

impl<C: FillableCollection> NonEmpty<C> {
    /// Generates a filled collection, for a field's `#[generator]`.
    pub fn generate_filled() -> impl ValueGenerator<Output = Self> {
        C::generate_filled().map_gen(Self)
    }
}

impl<C: FillableCollection> Deref for NonEmpty<C> {
    type Target = C;

    fn deref(&self) -> &C {
        &self.0
    }
}

impl<K, V> NonEmpty<IndexMap<K, V>>
where
    K: TypeGenerator + Hash + Eq + Clone,
    V: TypeGenerator,
{
    /// The keys, in order.
    #[must_use]
    pub fn key_names(&self) -> NonEmpty<Vec<K>> {
        NonEmpty(self.0.keys().cloned().collect())
    }
}

#[cfg(test)]
mod tests;

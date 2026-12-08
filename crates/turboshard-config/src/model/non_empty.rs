//! The `NonEmpty` wrapper for collections that the file must fill with at least
//! one entry.

use std::hash::Hash;
use std::ops::Deref;

use bolero_generator::{TypeGenerator, ValueGenerator};
use indexmap::IndexMap;
use serde::Serialize;
use turboshard_plan::PoolName;

mod collections;
mod fillable;
mod wire;

pub use fillable::FillableCollection;

/// # Profile Pool List
///
/// The pool names of one profile, at least one.
pub type PoolNames = NonEmpty<Vec<PoolName>>;

/// # Non-Empty Collection
///
/// A collection that holds at least one entry, checked when the file is read
/// and stated in the JSON Schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
#[serde(transparent)]
pub struct NonEmpty<C: FillableCollection>(
    #[generator(C::generate_filled())] C,
);

impl<C: FillableCollection> NonEmpty<C> {
    /// # Filled Collection Generator
    ///
    /// Generates a filled collection, for use in a field's `#[generator]`
    /// attribute.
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
    /// # Map Key Names
    ///
    /// Returns the keys of the map in their file order as a non-empty list.
    #[must_use]
    pub fn key_names(&self) -> NonEmpty<Vec<K>> {
        NonEmpty(self.0.keys().cloned().collect())
    }
}

#[cfg(test)]
mod non_empty_tests;

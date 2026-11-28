//! A collection the file must fill: its schema asks for an item.

use std::hash::Hash;
use std::ops::Deref;

use bolero_generator::{Driver, TypeGenerator, ValueGenerator};
use indexmap::IndexMap;
use turboshard_plan::PoolName;

mod lists;
mod many;
mod maps;
mod wire;

pub use many::Many;

/// The pools of a profile, at least one.
pub type PoolNames = NonEmpty<Vec<PoolName>>;

/// A collection with at least one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmpty<C: Many>(C);

impl<C: Many> TypeGenerator for NonEmpty<C> {
    fn generate<D: Driver>(driver: &mut D) -> Option<Self> {
        C::filled().generate(driver).map(Self)
    }
}

impl<C: Many> Deref for NonEmpty<C> {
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
    pub fn names(&self) -> NonEmpty<Vec<K>> {
        NonEmpty(self.0.keys().cloned().collect())
    }
}

//! Maps that can be required non-empty.

use std::hash::Hash;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use indexmap::IndexMap;
use schemars::Schema;

use super::FillableCollection;

impl<K: TypeGenerator + Hash + Eq, V: TypeGenerator> FillableCollection
    for IndexMap<K, V>
{
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }

    fn at_least_one(schema: &mut Schema) {
        schema.insert("minProperties".to_owned(), 1.into());
    }

    fn generate_filled() -> impl ValueGenerator<Output = Self> {
        produce::<Vec<(K, V)>>()
            .with()
            .len(1usize..=3)
            .map_gen(|pairs| pairs.into_iter().collect())
    }
}

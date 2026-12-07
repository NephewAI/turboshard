//! `Vec` and `IndexMap` as collections the file can be required to fill.

use std::hash::Hash;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use indexmap::IndexMap;
use schemars::Schema;

use super::FillableCollection;

impl<T: TypeGenerator> FillableCollection for Vec<T> {
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }

    fn require_entry(schema: &mut Schema) {
        schema.insert("minItems".to_owned(), 1.into());
    }

    fn generate_filled() -> impl ValueGenerator<Output = Self> {
        produce::<Self>().with().len(1usize..=3)
    }
}

impl<K: TypeGenerator + Hash + Eq, V: TypeGenerator> FillableCollection
    for IndexMap<K, V>
{
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }

    fn require_entry(schema: &mut Schema) {
        schema.insert("minProperties".to_owned(), 1.into());
    }

    fn generate_filled() -> impl ValueGenerator<Output = Self> {
        produce::<Vec<(K, V)>>()
            .with()
            .len(1usize..=3)
            .map_gen(|pairs| pairs.into_iter().collect())
    }
}

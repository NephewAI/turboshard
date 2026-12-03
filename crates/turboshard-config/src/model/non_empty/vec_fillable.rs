//! `Vec` as a collection the file can be required to fill.

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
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

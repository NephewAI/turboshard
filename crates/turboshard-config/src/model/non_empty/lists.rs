//! Lists that can be required non-empty.

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::Schema;

use super::FillableCollection;

impl<T: TypeGenerator> FillableCollection for Vec<T> {
    fn is_empty(&self) -> bool {
        Self::is_empty(self)
    }

    fn at_least_one(schema: &mut Schema) {
        schema.insert("minItems".to_owned(), 1.into());
    }

    fn generate_filled() -> impl ValueGenerator<Output = Self> {
        produce::<Self>().with().len(1usize..=3)
    }
}

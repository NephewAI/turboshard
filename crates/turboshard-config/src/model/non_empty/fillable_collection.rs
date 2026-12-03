//! What a collection must offer to be required non-empty.

use bolero_generator::ValueGenerator;
use schemars::Schema;

/// A collection that can be empty, and the schema key that says it may not.
pub trait FillableCollection: 'static {
    /// Whether it holds nothing.
    fn is_empty(&self) -> bool;

    /// Makes the collection's schema require at least one entry.
    fn require_entry(schema: &mut Schema);

    /// Generates a small, filled collection.
    fn generate_filled() -> impl ValueGenerator<Output = Self>;
}

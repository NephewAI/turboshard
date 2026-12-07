//! The trait a collection implements so that the file can require it to be
//! non-empty.

use bolero_generator::ValueGenerator;
use schemars::Schema;

/// # Fillable Collection
///
/// A collection that can be empty, together with the schema key that says it
/// may not be.
pub trait FillableCollection: 'static {
    /// # Collection Emptiness
    ///
    /// Returns whether the collection holds no entries.
    fn is_empty(&self) -> bool;

    /// # Require One Entry
    ///
    /// Adds the schema key that requires at least one entry.
    fn require_entry(schema: &mut Schema);

    /// # Small Collection Generator
    ///
    /// Generates a small collection with at least one entry.
    fn generate_filled() -> impl ValueGenerator<Output = Self>;
}

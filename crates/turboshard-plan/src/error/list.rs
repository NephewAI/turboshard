//! A list of names joined with commas.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use serde::Serialize;

/// Names joined with commas, for messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TypeGenerator)]
pub struct CommaList<T>(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<T>,
);

impl<T: fmt::Display> fmt::Display for CommaList<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut items = self.0.iter();
        if let Some(first) = items.next() {
            write!(f, "{first}")?;
        }
        items.try_for_each(|item| write!(f, ", {item}"))
    }
}

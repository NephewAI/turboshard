//! Where an edit lands.

use bolero_generator::TypeGenerator;

/// Where an edit lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum EditPlace {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file no task lists as an input.
    Outside,
}

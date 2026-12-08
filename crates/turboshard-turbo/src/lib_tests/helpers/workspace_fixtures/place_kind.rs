//! Where an edit to a fixture workspace lands.

use bolero_generator::TypeGenerator;

/// Where an edit lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum PlaceKind {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file that no task lists as an input.
    Outside,
}

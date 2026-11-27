//! How a shard's `runs-on` is written.

use bolero_generator::TypeGenerator;

/// How a shard's `runs-on` is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum Runs {
    /// One label.
    Label,
    /// Several labels.
    Labels,
    /// A group and labels.
    Group,
}
